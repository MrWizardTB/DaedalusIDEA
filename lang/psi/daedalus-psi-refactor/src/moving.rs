//! Move: a top-level item (function, class, struct, …) to another,
//! existing file of the project, fixing imports. Rust (`use crate::…`),
//! Python (`from … import …`, `import m` + `m.name`) and JavaScript /
//! TypeScript (named imports with relative specifiers).
//!
//! What it changes, each shown in the preview:
//! - the source file: the item (with its doc comments and attributes)
//!   is removed; an import of it is added when the file still uses it;
//!   imports only the item used are removed;
//! - the destination: the item is appended, with the imports it needs
//!   (copied from the source) and imports of source items it uses;
//! - every other file of the project index that imports the item from the
//!   source: the import (or `crate::a::Name` / `a.Name` path) points at
//!   the destination.
//!
//! Matching is by module path and name, not by type resolution: the plan
//! is marked heuristic and the limits are listed in its notes.

use std::path::{Component, Path, PathBuf};

use daedalus_lang::Language;
use daedalus_psi_core::{PsiElement, PsiFile, PsiKind, TextRange};

use crate::{FileChange, Project, RefactorPlan, language_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Family {
    Rust,
    Python,
    Js,
}

impl Family {
    fn of(lang: Language) -> Option<Self> {
        match lang {
            Language::Rust => Some(Self::Rust),
            Language::Python => Some(Self::Python),
            Language::JavaScript | Language::TypeScript => Some(Self::Js),
            _ => None,
        }
    }

    fn has(self, path: &Path) -> bool {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match self {
            Self::Rust => ext == "rs",
            Self::Python => ext == "py",
            Self::Js => matches!(
                ext,
                "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts"
            ),
        }
    }
}

// ---- module paths -----------------------------------------------------------

fn components(p: &Path) -> Vec<String> {
    p.components()
        .filter_map(|c| match c {
            Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

/// `src/a/b.rs` → `crate::a::b`; `src/lib.rs` → `crate`; `src/a/mod.rs` →
/// `crate::a`. The part after the last `src` folder (one crate).
fn rust_module(rel: &Path) -> Option<String> {
    let comps = components(rel);
    let src = comps.iter().rposition(|c| c == "src")?;
    let mut parts: Vec<String> = comps[src + 1..].to_vec();
    let last = parts.pop()?;
    let stem = last.strip_suffix(".rs")?;
    let top = parts.is_empty();
    if !(stem == "mod" || top && matches!(stem, "lib" | "main")) {
        parts.push(stem.to_owned());
    }
    let mut out = String::from("crate");
    for p in parts {
        out.push_str("::");
        out.push_str(&p);
    }
    Some(out)
}

/// The crate root folder of `rel` (the path up to `src`), to tell crates
/// of a workspace apart.
fn rust_crate(rel: &Path) -> Option<PathBuf> {
    let comps = components(rel);
    let src = comps.iter().rposition(|c| c == "src")?;
    Some(comps[..src].iter().collect())
}

/// `pkg/mod.py` → `pkg.mod`; `pkg/__init__.py` → `pkg`; a leading `src/`
/// (src layout) is not part of the name.
fn py_module(rel: &Path) -> String {
    let mut parts = components(rel);
    if let Some(last) = parts.last_mut()
        && let Some(s) = last.strip_suffix(".py")
    {
        *last = s.to_owned();
    }
    if parts.last().is_some_and(|l| l == "__init__") {
        parts.pop();
    }
    if parts.len() > 1 && parts[0] == "src" {
        parts.remove(0);
    }
    parts.join(".")
}

/// The package a Python module's relative imports start from.
fn py_package(rel: &Path) -> Vec<String> {
    let m = py_module(rel);
    let mut parts: Vec<String> = m.split('.').map(str::to_owned).collect();
    if rel.file_name().and_then(|n| n.to_str()) != Some("__init__.py") {
        parts.pop();
    }
    parts
}

/// A `from` module as written (`.a`, `..b.c`, `a.b`) → absolute.
fn py_absolute(importer: &Path, module: &str) -> String {
    let dots = module.chars().take_while(|c| *c == '.').count();
    if dots == 0 {
        return module.to_owned();
    }
    let mut pkg = py_package(importer);
    for _ in 1..dots {
        pkg.pop();
    }
    let rest = &module[dots..];
    if !rest.is_empty() {
        pkg.push(rest.to_owned());
    }
    pkg.join(".")
}

fn strip_js_ext(p: &Path) -> PathBuf {
    match p.extension().and_then(|e| e.to_str()) {
        Some("js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts") => p.with_extension(""),
        _ => p.to_path_buf(),
    }
}

fn normalize(p: &Path) -> PathBuf {
    let mut out: Vec<String> = Vec::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::Normal(s) => out.push(s.to_string_lossy().into_owned()),
            _ => {}
        }
    }
    out.iter().collect()
}

/// The file a relative specifier of `importer` names, without extension
/// (`./a`, `../lib/a.js` → `lib/a`). `None` for packages.
fn js_resolve(importer: &Path, spec: &str) -> Option<PathBuf> {
    if !spec.starts_with('.') {
        return None;
    }
    let dir = importer.parent().unwrap_or(Path::new(""));
    Some(strip_js_ext(&normalize(&dir.join(spec))))
}

/// Does the specifier of `importer` name `target` (relative path)?
fn js_names(importer: &Path, spec: &str, target: &Path) -> bool {
    let Some(r) = js_resolve(importer, spec) else {
        return false;
    };
    let t = strip_js_ext(target);
    r == t || r.join("index") == t
}

/// The specifier `importer` uses for `target`, keeping the extension style
/// of `like` (a specifier with `.js` keeps one).
fn js_spec(importer: &Path, target: &Path, like: Option<&str>) -> String {
    let from = components(importer.parent().unwrap_or(Path::new("")));
    let to = components(&strip_js_ext(target));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts: Vec<String> = vec!["..".into(); from.len() - common];
    parts.extend(to[common..].iter().cloned());
    let mut s = parts.join("/");
    if !s.starts_with("..") {
        s = format!("./{s}");
    }
    if let Some(ext) = like
        .and_then(|l| Path::new(l).extension())
        .and_then(|e| e.to_str())
    {
        s.push('.');
        s.push_str(ext);
    }
    s
}

/// Where a file's items are imported from: a module path (Rust, Python)
/// or the file itself (JS, compared per importer).
#[derive(Clone, Debug)]
struct Module {
    rel: PathBuf,
    path: String,
}

impl Module {
    fn new(family: Family, rel: &Path) -> Result<Self, String> {
        let path = match family {
            Family::Rust => rust_module(rel)
                .ok_or_else(|| format!("{} is not inside a crate's src/ folder", rel.display()))?,
            Family::Python => py_module(rel),
            Family::Js => strip_js_ext(rel).display().to_string(),
        };
        Ok(Self {
            rel: rel.to_path_buf(),
            path,
        })
    }
}

// ---- import statements --------------------------------------------------------

/// One import statement, parsed from its text.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Import {
    range: TextRange,
    /// Rust: `pub ` etc.; JS: `import` / `import type` / `export`.
    lead: String,
    /// Rust path prefix, Python module as written, JS specifier.
    module: String,
    /// Entries as written: `Name`, `Name as N`, `type Name`.
    names: Vec<String>,
    /// JS default or namespace part (`React`, `* as ns`).
    default: Option<String>,
    quote: char,
}

/// The name an entry imports (`type A as B` → `A`).
fn entry_name(e: &str) -> &str {
    let e = e.trim();
    let e = e.strip_prefix("type ").unwrap_or(e).trim();
    e.split(" as ").next().unwrap_or(e).trim()
}

/// The name an entry binds in the importing file (`A as B` → `B`).
fn entry_binding(e: &str) -> &str {
    let e = e.trim();
    e.rsplit(" as ").next().unwrap_or(e).trim()
}

fn split_list(s: &str) -> Vec<String> {
    s.split(',')
        .map(|p| p.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|p| !p.is_empty())
        .collect()
}

fn parse_rust_use(t: &str, range: TextRange) -> Option<Import> {
    let t = t.trim().strip_suffix(';')?.trim();
    let at = t.find("use ")?;
    let lead = t[..at].to_owned();
    if !lead.trim().is_empty() && !lead.trim_start().starts_with("pub") {
        return None;
    }
    let path: String = t[at + 4..].split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some(i) = path.find("::{") {
        let inner = path[i + 3..].strip_suffix('}')?;
        if inner.contains('{') {
            return None;
        }
        return Some(Import {
            range,
            lead,
            module: path[..i].to_owned(),
            names: split_list(inner),
            default: None,
            quote: '"',
        });
    }
    let i = path.split(" as ").next()?.rfind("::")?;
    Some(Import {
        range,
        lead,
        module: path[..i].to_owned(),
        names: vec![path[i + 2..].to_owned()],
        default: None,
        quote: '"',
    })
}

fn parse_py_from(t: &str, range: TextRange) -> Option<Import> {
    let t = t.trim().strip_prefix("from ")?;
    let (module, rest) = t.split_once(" import ")?;
    let rest = rest.replace(['(', ')', '\\'], " ");
    if rest.trim() == "*" {
        return None;
    }
    Some(Import {
        range,
        lead: String::new(),
        module: module.trim().to_owned(),
        names: split_list(&rest),
        default: None,
        quote: '"',
    })
}

fn parse_js_import(t: &str, range: TextRange) -> Option<Import> {
    let t = t.trim().trim_end_matches(';').trim();
    let q = t.chars().last().filter(|c| matches!(c, '\'' | '"'))?;
    let open = t[..t.len() - 1].rfind(q)?;
    let spec = &t[open + 1..t.len() - 1];
    let head = t[..open].trim().strip_suffix("from")?.trim();
    let (lead, clause) = if let Some(c) = head.strip_prefix("import type ") {
        ("import type", c)
    } else if let Some(c) = head.strip_prefix("import ") {
        ("import", c)
    } else {
        ("export", head.strip_prefix("export ")?)
    };
    let (default, names) = match (clause.find('{'), clause.rfind('}')) {
        (Some(a), Some(b)) if a < b => {
            let d = clause[..a].trim().trim_end_matches(',').trim();
            (
                (!d.is_empty()).then(|| d.to_owned()),
                split_list(&clause[a + 1..b]),
            )
        }
        _ => (Some(clause.trim().to_owned()), Vec::new()),
    };
    Some(Import {
        range,
        lead: lead.to_owned(),
        module: spec.to_owned(),
        names,
        default,
        quote: q,
    })
}

fn render(family: Family, imp: &Import, module: &str, names: &[String]) -> String {
    match family {
        Family::Rust => {
            if names.len() == 1 {
                format!("{}use {module}::{};", imp.lead, names[0])
            } else {
                format!("{}use {module}::{{{}}};", imp.lead, names.join(", "))
            }
        }
        Family::Python => format!("from {module} import {}", names.join(", ")),
        Family::Js => {
            let q = imp.quote;
            let mut clause = imp.default.clone().unwrap_or_default();
            if !names.is_empty() {
                if !clause.is_empty() {
                    clause.push_str(", ");
                }
                clause.push_str(&format!("{{ {} }}", names.join(", ")));
            }
            format!("{} {clause} from {q}{module}{q};", imp.lead)
        }
    }
}

/// A fresh import of `names` from `module`.
fn new_import(family: Family, module: &str, names: &[String], quote: char) -> String {
    let imp = Import {
        range: TextRange::empty(0),
        lead: if family == Family::Js {
            "import".into()
        } else {
            String::new()
        },
        module: module.to_owned(),
        names: Vec::new(),
        default: None,
        quote,
    };
    render(family, &imp, module, names)
}

/// The top-level import statements of a file.
fn imports(file: &PsiFile, family: Family) -> Vec<Import> {
    file.children(PsiElement::ROOT)
        .filter_map(|e| {
            let t = file.text_of(e);
            let r = file.range(e);
            match family {
                Family::Rust if file.raw_kind(e) == "use_declaration" => parse_rust_use(t, r),
                Family::Python if file.raw_kind(e) == "import_from_statement" => {
                    parse_py_from(t, r)
                }
                Family::Js
                    if file.raw_kind(e) == "import_statement"
                        || file.raw_kind(e) == "export_statement" && t.contains(" from ") =>
                {
                    parse_js_import(t, r)
                }
                _ => None,
            }
        })
        .collect()
}

/// Python `import a.b` (no alias) statements: the module names.
fn py_plain_imports(file: &PsiFile) -> Vec<String> {
    file.children(PsiElement::ROOT)
        .filter(|e| file.raw_kind(*e) == "import_statement")
        .flat_map(|e| {
            let t = file.text_of(e).trim().strip_prefix("import ").unwrap_or("");
            split_list(t)
                .into_iter()
                .filter(|m| !m.contains(" as "))
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Does `imp` import from the module `m`, as seen from `importer`?
fn imports_from(family: Family, imp: &Import, importer: &Path, m: &Module) -> bool {
    match family {
        Family::Rust => rust_absolute(importer, &imp.module).as_deref() == Some(m.path.as_str()),
        Family::Python => py_absolute(importer, &imp.module) == m.path,
        Family::Js => js_names(importer, &imp.module, &m.rel),
    }
}

/// A `use` prefix as written → `crate::…` (`self::`, `super::`).
fn rust_absolute(importer: &Path, prefix: &str) -> Option<String> {
    let here = rust_module(importer)?;
    let mut parts: Vec<&str> = here.split("::").collect();
    let mut rest = prefix;
    if let Some(r) = rest
        .strip_prefix("self::")
        .or((rest == "self").then_some(""))
    {
        rest = r;
    } else if rest.starts_with("super") {
        while let Some(r) = rest
            .strip_prefix("super::")
            .or((rest == "super").then_some(""))
        {
            if parts.len() > 1 {
                parts.pop();
            }
            rest = r;
        }
    } else {
        return Some(prefix.to_owned());
    }
    let mut out = parts.join("::");
    if !rest.is_empty() {
        out.push_str("::");
        out.push_str(rest);
    }
    Some(out)
}

/// How `importer` writes an import of the module `m`.
fn module_for(family: Family, importer: &Path, m: &Module, like: Option<&str>) -> String {
    match family {
        Family::Rust | Family::Python => m.path.clone(),
        Family::Js => js_spec(importer, &m.rel, like),
    }
}

// ---- edits of one file ----------------------------------------------------------

/// Edits of one file plus import lines to add after its imports.
struct Edits {
    text: String,
    edits: Vec<(TextRange, String)>,
    /// Where new import lines go: the end of the last import, or 0.
    anchor: u32,
    added: Vec<String>,
}

impl Edits {
    fn new(file: &PsiFile, family: Family) -> Self {
        let anchor = file
            .children(PsiElement::ROOT)
            .filter(|e| {
                file.kind(*e) == PsiKind::Import
                    || family == Family::Python && file.raw_kind(*e) == "import_statement"
            })
            .map(|e| file.range(e).end)
            .max()
            .unwrap_or(0);
        Self {
            text: file.text().to_owned(),
            edits: Vec::new(),
            anchor,
            added: Vec::new(),
        }
    }

    fn add_import(&mut self, line: String) {
        if !self.added.contains(&line) && !self.text.lines().any(|l| l.trim() == line) {
            self.added.push(line);
        }
    }

    fn finish(mut self) -> Vec<(TextRange, String)> {
        if !self.added.is_empty() {
            let block = self.added.join("\n");
            if let Some(e) = self
                .edits
                .iter_mut()
                .find(|(r, _)| r.is_empty() && r.start == self.anchor && self.anchor > 0)
            {
                // Text is inserted at the same place: the imports go first.
                e.1 = format!("\n{block}{}", e.1);
            } else if self.anchor == 0 {
                let blank = if self.text.is_empty() { "" } else { "\n" };
                self.edits
                    .push((TextRange::empty(0), format!("{block}\n{blank}")));
            } else if let Some(e) = self
                .edits
                .iter_mut()
                .find(|(r, _)| r.end == self.anchor && !r.is_empty())
            {
                if e.1.is_empty() {
                    // The last import was removed: put the new ones there,
                    // keeping the blank lines it was followed by.
                    let removed = &self.text[e.0.as_range()];
                    let tail = &removed[removed.trim_end().len()..];
                    e.1 = if tail.is_empty() {
                        format!("{block}\n")
                    } else {
                        format!("{block}{tail}")
                    };
                } else {
                    e.1 = format!("{}\n{block}", e.1);
                }
            } else {
                self.edits
                    .push((TextRange::empty(self.anchor), format!("\n{block}")));
            }
        }
        self.edits.sort_by_key(|(r, _)| r.start);
        self.edits
    }
}

/// The range of a whole statement with its line break, for removal.
fn whole_lines(text: &str, r: TextRange) -> TextRange {
    let start = text[..r.start as usize].rfind('\n').map_or(0, |i| i + 1);
    let start = if text[start..r.start as usize].trim().is_empty() {
        start as u32
    } else {
        r.start
    };
    let end = match text[r.end as usize..].find('\n') {
        Some(i) if text[r.end as usize..r.end as usize + i].trim().is_empty() => {
            r.end + i as u32 + 1
        }
        _ => r.end,
    };
    TextRange::new(start, end)
}

/// Rewrite `imp` without the entries in `drop` (removed when nothing is
/// left), and with `extra` statements after it.
fn rewrite_import(
    family: Family,
    e: &mut Edits,
    imp: &Import,
    drop: &[String],
    extra: Option<String>,
) {
    let keep: Vec<String> = imp
        .names
        .iter()
        .filter(|n| !drop.contains(n))
        .cloned()
        .collect();
    let mut out = if keep.is_empty() && imp.default.is_none() {
        String::new()
    } else {
        render(family, imp, &imp.module, &keep)
    };
    if let Some(x) = extra {
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&x);
    }
    if out.is_empty() {
        let r = whole_lines(&e.text, imp.range);
        // The first statement of the file: the blank lines after it go too.
        let r = if r.start == 0 {
            swallow_blank_lines(&e.text, r)
        } else {
            r
        };
        // Keep the anchor on a real boundary.
        if e.anchor == imp.range.end {
            e.anchor = r.end;
            e.edits.push((r, String::new()));
            return;
        }
        e.edits.push((r, String::new()));
    } else {
        e.edits.push((imp.range, out));
    }
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

/// Word-bounded occurrences of `needle` in `text`, outside `skip`.
fn occurrences(text: &str, needle: &str, skip: &[TextRange]) -> Vec<TextRange> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find(needle) {
        let s = from + i;
        let e = s + needle.len();
        from = e;
        let before = s.checked_sub(1).map(|j| bytes[j]);
        let after = bytes.get(e).copied();
        if before.is_some_and(|b| is_word(b) || b == b':' || b == b'.')
            || after.is_some_and(is_word)
        {
            continue;
        }
        let r = TextRange::new(s as u32, e as u32);
        if !skip.iter().any(|k| k.contains_range(r)) {
            out.push(r);
        }
    }
    out
}

/// Identifiers named `name` in `file`, outside `skip`.
fn uses(file: &PsiFile, name: &str, skip: TextRange) -> bool {
    file.elements().any(|e| {
        file.kind(e) == PsiKind::Identifier
            && file.name(e) == Some(name)
            && !skip.contains_range(file.range(e))
    })
}

/// Like [`uses`], also skipping every import statement.
fn uses_outside_imports(file: &PsiFile, name: &str, skip: TextRange) -> bool {
    let imports: Vec<TextRange> = file
        .children(PsiElement::ROOT)
        .filter(|e| file.kind(*e) == PsiKind::Import || file.raw_kind(*e) == "import_statement")
        .map(|e| file.range(e))
        .collect();
    file.elements().any(|e| {
        let r = file.range(e);
        file.kind(e) == PsiKind::Identifier
            && file.name(e) == Some(name)
            && !skip.contains_range(r)
            && !imports.iter().any(|i| i.contains_range(r))
    })
}

// ---- the item ---------------------------------------------------------------------

/// The top-level item at `offset`: (statement, declaration, name).
fn item_at(file: &PsiFile, offset: u32) -> Result<(PsiElement, PsiElement, String), String> {
    let at = file.element_at(offset);
    let top = file
        .ancestors_and_self(at)
        .find(|e| file.parent(*e) == Some(PsiElement::ROOT))
        .ok_or("Put the caret on a top-level function, class or type to move")?;
    let decl = file
        .ancestors_and_self(top)
        .take(1)
        .chain(file.descendants(top))
        .find(|d| {
            let k = file.kind(*d);
            (k.is_type() || k.is_callable() || k == PsiKind::Variable || k == PsiKind::Module)
                && k != PsiKind::Impl
                && file.name(*d).is_some()
        })
        .ok_or("Put the caret on a top-level function, class or type to move")?;
    // A top-level `const a = 1, b = 2` is not one item.
    let decls = file
        .children(top)
        .filter(|d| file.kind(*d) == PsiKind::Variable)
        .count();
    if file.kind(decl) == PsiKind::Variable && decls > 1 {
        return Err("Move one declaration at a time".into());
    }
    let name = file.name(decl).unwrap_or_default().to_owned();
    Ok((top, decl, name))
}

/// The item with its leading doc comments and attributes, as whole lines
/// plus one following blank line.
fn item_range(file: &PsiFile, top: PsiElement) -> TextRange {
    let text = file.text();
    let kids: Vec<PsiElement> = file.children(PsiElement::ROOT).collect();
    let mut start = file.range(top).start;
    if let Some(i) = kids.iter().position(|k| *k == top) {
        for k in kids[..i].iter().rev() {
            let r = file.range(*k);
            let between = &text[r.end as usize..start as usize];
            let attached = between.matches('\n').count() <= 1 && between.trim().is_empty();
            let lead = file.kind(*k) == PsiKind::Comment
                || matches!(file.raw_kind(*k), "attribute_item" | "decorator");
            if !(attached && lead) {
                break;
            }
            start = r.start;
        }
    }
    swallow_blank_lines(
        text,
        whole_lines(text, TextRange::new(start, file.range(top).end)),
    )
}

/// `r` (whole lines) plus the blank lines after it; at the end of the
/// file, the blank lines before it instead.
fn swallow_blank_lines(text: &str, r: TextRange) -> TextRange {
    let mut end = r.end as usize;
    while let Some(i) = text[end..].find('\n') {
        if !text[end..end + i].trim().is_empty() {
            break;
        }
        end += i + 1;
    }
    let mut start = r.start as usize;
    if text[end..].trim().is_empty() {
        end = text.len();
        while start > 0 && text[..start].ends_with("\n\n") {
            start -= 1;
        }
    }
    TextRange::new(start as u32, end as u32)
}

/// Top-level declaration names of a file (not imports).
fn top_names(file: &PsiFile) -> Vec<(String, PsiElement)> {
    file.children(PsiElement::ROOT)
        .filter(|e| file.kind(*e) != PsiKind::Import)
        .filter_map(|top| {
            let d = file
                .ancestors_and_self(top)
                .take(1)
                .chain(file.descendants(top))
                .find(|d| {
                    let k = file.kind(*d);
                    (k.is_type()
                        || k.is_callable()
                        || k == PsiKind::Variable
                        || k == PsiKind::Module)
                        && k != PsiKind::Impl
                })?;
            Some((file.name(d)?.to_owned(), top))
        })
        .collect()
}

fn is_exported(file: &PsiFile, top: PsiElement, family: Family) -> bool {
    let t = file.text_of(top).trim_start();
    match family {
        Family::Rust => t.starts_with("pub"),
        Family::Python => true,
        Family::Js => t.starts_with("export"),
    }
}

// ---- move ---------------------------------------------------------------------------

/// Move the top-level item at byte `offset` of `file` (the project's file
/// `project.this`) to the existing file `to` (relative to the project root).
pub fn move_symbol(
    file: &PsiFile,
    offset: u32,
    to: &Path,
    project: &Project<'_>,
) -> Result<RefactorPlan, String> {
    let lang = language_of(file);
    let family = Family::of(lang).ok_or_else(|| {
        format!(
            "Move is available for Rust, Python, JavaScript and TypeScript, not {}",
            lang.display_name()
        )
    })?;
    let this = project
        .this
        .ok_or("Move works on a file of the open project: save this file in the project first")?;
    let to = to.strip_prefix(project.root).unwrap_or(to);
    let to = normalize(to);
    if to.as_os_str().is_empty() {
        return Err("Type the file to move it to".into());
    }
    if to == normalize(this) {
        return Err("The item is already in that file".into());
    }
    if !family.has(&to) {
        return Err(format!(
            "Move it to a {} file",
            match family {
                Family::Rust => ".rs",
                Family::Python => ".py",
                Family::Js => ".js / .ts",
            }
        ));
    }
    let abs = project.root.join(&to);
    let read = |p: &Path| (project.open_text)(p).or_else(|| std::fs::read_to_string(p).ok());
    let dest_text = read(&abs).ok_or_else(|| {
        format!(
            "{} does not exist: create it first (File › New), then move",
            to.display()
        )
    })?;
    if family == Family::Rust && rust_crate(&to) != rust_crate(this) {
        return Err("Move within one crate: the destination is in another crate".into());
    }
    let src_mod = Module::new(family, this)?;
    let dst_mod = Module::new(family, &to)?;

    let (top, _decl, name) = item_at(file, offset)?;
    let text = file.text();
    if family == Family::Js && file.text_of(top).trim_start().starts_with("export default") {
        return Err("Move a named export: default exports are not supported".into());
    }
    let range = item_range(file, top);
    let dest = daedalus_psi_parser::parse(Language::from_path(&to), &dest_text);
    if top_names(&dest).iter().any(|(n, _)| *n == name) {
        return Err(format!("{} already declares {name}", to.display()));
    }
    let mut notes = Vec::new();

    // The moved text, made visible to the source when needed.
    let top_start = file.range(top).start;
    let whole = &text[range.as_range()];
    let lead = whole.len() - whole.trim_start_matches(['\n', '\r']).len();
    let mut moved = whole[lead..].trim_end().to_owned();
    let still_used = uses(file, &name, range);
    if !is_exported(file, top, family) {
        let at = (top_start - range.start) as usize - lead;
        match family {
            Family::Rust => {
                moved.insert_str(at, "pub(crate) ");
                notes.push(format!(
                    "{name} becomes pub(crate) so its old module can reach it"
                ));
            }
            Family::Js => moved.insert_str(at, "export "),
            Family::Python => {}
        }
    }

    // ---- source file
    let src_imports = imports(file, family);
    let mut src = Edits::new(file, family);
    src.edits.push((range, String::new()));
    if src.anchor >= range.start && src.anchor <= range.end {
        src.anchor = range.start;
    }
    if still_used {
        src.add_import(new_import(
            family,
            &module_for(family, this, &dst_mod, None),
            std::slice::from_ref(&name),
            '\'',
        ));
    }

    // ---- what the item needs in its new file
    let item_idents: Vec<String> = file
        .descendants(top)
        .filter(|e| file.kind(*e) == PsiKind::Identifier)
        .filter_map(|e| file.name(e).map(str::to_owned))
        .collect();
    let mut dst = Edits::new(&dest, family);
    let dest_imports = imports(&dest, family);
    let dest_binds = |b: &str| {
        dest_imports
            .iter()
            .any(|i| i.names.iter().any(|n| entry_binding(n) == b))
            || top_names(&dest).iter().any(|(n, _)| n == b)
    };
    for imp in &src_imports {
        let needed: Vec<String> = imp
            .names
            .iter()
            .filter(|n| item_idents.iter().any(|i| i == entry_binding(n)))
            .filter(|n| !dest_binds(entry_binding(n)))
            .cloned()
            .collect();
        // Rewritten for the destination: absolute module / new specifier.
        let module = match family {
            Family::Rust => rust_absolute(this, &imp.module).unwrap_or(imp.module.clone()),
            Family::Python => py_absolute(this, &imp.module),
            Family::Js => match js_resolve(this, &imp.module) {
                Some(p) => js_spec(&to, &p, Some(&imp.module)),
                None => imp.module.clone(),
            },
        };
        let same = |m: &str| match family {
            Family::Js => js_resolve(&to, m) == Some(strip_js_ext(&to)),
            _ => m == dst_mod.path,
        };
        if !needed.is_empty() && !same(&module) {
            let mut fresh = imp.clone();
            fresh.default = None;
            if family == Family::Js && fresh.lead == "export" {
                fresh.lead = "import".into();
            }
            dst.add_import(render(family, &fresh, &module, &needed));
        }
        // Entries only the item used leave the source.
        let unused: Vec<String> = imp
            .names
            .iter()
            .filter(|n| item_idents.iter().any(|i| i == entry_binding(n)))
            .filter(|n| !uses_outside_imports(file, entry_binding(n), range))
            .filter(|_| !(family == Family::Js && imp.lead == "export"))
            .cloned()
            .collect();
        if !unused.is_empty() {
            rewrite_import(family, &mut src, imp, &unused, None);
        }
    }
    // Python `import os` the item uses.
    if family == Family::Python {
        let dest_plain = py_plain_imports(&dest);
        for m in py_plain_imports(file) {
            let head = m.split('.').next().unwrap_or(&m).to_owned();
            if item_idents.contains(&head) && !dest_plain.contains(&m) {
                dst.add_import(format!("import {m}"));
            }
        }
    }
    // Source items the moved one uses: imported from the source.
    let mut from_src: Vec<String> = Vec::new();
    let mut hidden: Vec<String> = Vec::new();
    for (n, t) in top_names(file) {
        if n == name || !item_idents.contains(&n) || from_src.contains(&n) {
            continue;
        }
        if !is_exported(file, t, family) {
            hidden.push(n.clone());
        }
        from_src.push(n);
    }
    if !from_src.is_empty() {
        dst.add_import(new_import(
            family,
            &module_for(family, &to, &src_mod, None),
            &from_src,
            '\'',
        ));
    }
    if !hidden.is_empty() {
        notes.push(format!(
            "{} {} {} in {}: make {} visible ({})",
            name,
            "uses",
            hidden.join(", "),
            this.display(),
            if hidden.len() == 1 { "it" } else { "them" },
            match family {
                Family::Rust => "pub(crate)",
                _ => "export",
            }
        ));
    }
    if family == Family::Python && still_used && !from_src.is_empty() {
        notes.push(format!(
            "{} and {} now import each other: Python may fail with a circular import",
            this.display(),
            to.display()
        ));
    }
    // The destination's own imports of the item from the source go.
    for imp in &dest_imports {
        if imports_from(family, imp, &to, &src_mod) {
            let own: Vec<String> = imp
                .names
                .iter()
                .filter(|n| entry_name(n) == name)
                .cloned()
                .collect();
            if !own.is_empty() {
                rewrite_import(family, &mut dst, imp, &own, None);
            }
        }
    }
    let sep = match family {
        Family::Python => "\n\n\n",
        _ => "\n\n",
    };
    let body = dest_text.trim_end_matches(['\n', ' ', '\t']);
    let end = body.len() as u32;
    dst.edits.push((
        TextRange::new(end, dest_text.len() as u32),
        if body.is_empty() {
            format!("{moved}\n")
        } else {
            format!("{sep}{moved}\n")
        },
    ));
    // Qualified paths in the destination (`crate::a::Name`) become local.
    if family == Family::Rust {
        let q = format!("{}::{name}", src_mod.path);
        let skip: Vec<TextRange> = dest_imports.iter().map(|i| i.range).collect();
        for r in occurrences(&dest_text, &q, &skip) {
            dst.edits.push((r, name.clone()));
        }
    }

    // ---- the other files of the project
    let mut others: Vec<FileChange> = Vec::new();
    let mut checked = 0;
    for (rel, _) in project.index.files() {
        if rel == this || rel == to.as_path() || !family.has(rel) {
            continue;
        }
        let abs = project.root.join(rel);
        let Some(t) = read(&abs) else { continue };
        if !t.contains(name.as_str()) {
            continue;
        }
        checked += 1;
        let other = daedalus_psi_parser::parse(Language::from_path(rel), &t);
        let mut e = Edits::new(&other, family);
        let imps = imports(&other, family);
        let to_dst = imps
            .iter()
            .find(|i| imports_from(family, i, rel, &dst_mod))
            .cloned();
        let mut moved_entries: Vec<String> = Vec::new();
        for imp in &imps {
            if !imports_from(family, imp, rel, &src_mod) {
                continue;
            }
            let mine: Vec<String> = imp
                .names
                .iter()
                .filter(|n| entry_name(n) == name)
                .cloned()
                .collect();
            if mine.is_empty() {
                continue;
            }
            if to_dst.is_none() && imp.names.len() == mine.len() && imp.default.is_none() {
                // Only the item: point the statement at the destination.
                let m = module_for(family, rel, &dst_mod, Some(&imp.module));
                e.edits
                    .push((imp.range, render(family, imp, &m, &imp.names)));
            } else if to_dst.is_some() {
                rewrite_import(family, &mut e, imp, &mine, None);
                moved_entries.extend(mine);
            } else {
                let m = module_for(family, rel, &dst_mod, Some(&imp.module));
                let mut fresh = imp.clone();
                fresh.default = None;
                let extra = render(family, &fresh, &m, &mine);
                rewrite_import(family, &mut e, imp, &mine, Some(extra));
            }
        }
        if let (Some(d), false) = (&to_dst, moved_entries.is_empty()) {
            let mut names = d.names.clone();
            names.extend(moved_entries);
            e.edits
                .push((d.range, render(family, d, &d.module, &names)));
        }
        // Qualified paths: `crate::a::Name`, Python `a.Name` after `import a`.
        let skip: Vec<TextRange> = imps.iter().map(|i| i.range).collect();
        match family {
            Family::Rust => {
                let q = format!("{}::{name}", src_mod.path);
                for r in occurrences(&t, &q, &skip) {
                    e.edits.push((r, format!("{}::{name}", dst_mod.path)));
                }
            }
            Family::Python if py_plain_imports(&other).contains(&src_mod.path) => {
                let q = format!("{}.{name}", src_mod.path);
                let found = occurrences(&t, &q, &skip);
                for r in &found {
                    e.edits.push((*r, format!("{}.{name}", dst_mod.path)));
                }
                if !found.is_empty() && !py_plain_imports(&other).contains(&dst_mod.path) {
                    e.add_import(format!("import {}", dst_mod.path));
                }
            }
            _ => {}
        }
        let edits = e.finish();
        if !edits.is_empty() {
            others.push(FileChange {
                path: Some(rel.to_path_buf()),
                edits,
                text: t,
            });
        }
    }
    others.sort_by(|a, b| a.path.cmp(&b.path));
    notes.push(format!(
        "Imports are matched by module path and name ({checked} other file(s) mention {name}): review every change"
    ));
    match family {
        Family::Rust => notes.push(
            "Not updated: glob imports (`use a::*`), `super::` paths in code, and paths from other crates"
                .into(),
        ),
        Family::Python => notes.push("Not updated: `from a import *` and aliased `import a as b`".into()),
        Family::Js => notes.push(
            "Not updated: package (non-relative) imports, require() and dynamic import()".into(),
        ),
    }
    let mut changes = vec![FileChange {
        path: None,
        edits: src.finish(),
        text: text.to_owned(),
    }];
    changes.push(FileChange {
        path: Some(to.clone()),
        edits: dst.finish(),
        text: dest_text,
    });
    changes.extend(others);
    Ok(RefactorPlan {
        title: format!("Move {name} → {}", to.display()),
        changes,
        notes,
        heuristic: true,
        select: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_paths() {
        assert_eq!(
            rust_module(Path::new("src/lib.rs")).as_deref(),
            Some("crate")
        );
        assert_eq!(
            rust_module(Path::new("src/a/mod.rs")).as_deref(),
            Some("crate::a")
        );
        assert_eq!(
            rust_module(Path::new("crates/x/src/a/b.rs")).as_deref(),
            Some("crate::a::b")
        );
        assert_eq!(rust_module(Path::new("build.rs")), None);
        assert_eq!(py_module(Path::new("src/pkg/__init__.py")), "pkg");
        assert_eq!(py_module(Path::new("pkg/util.py")), "pkg.util");
        assert_eq!(py_absolute(Path::new("pkg/a.py"), ".b"), "pkg.b");
        assert_eq!(py_absolute(Path::new("pkg/sub/a.py"), "..b"), "pkg.b");
        assert_eq!(
            js_spec(Path::new("src/a.ts"), Path::new("src/lib/b.ts"), None),
            "./lib/b"
        );
        assert_eq!(
            js_spec(
                Path::new("src/x/a.ts"),
                Path::new("src/b.ts"),
                Some("./c.js")
            ),
            "../b.js"
        );
        assert!(js_names(
            Path::new("src/x/a.ts"),
            "../b.js",
            Path::new("src/b.ts")
        ));
        assert_eq!(
            rust_absolute(Path::new("src/a/b.rs"), "super::c").as_deref(),
            Some("crate::a::c")
        );
    }

    #[test]
    fn import_parsing_and_rendering() {
        let r = TextRange::empty(0);
        let i = parse_rust_use("pub use crate::a::{B, C as D};", r).unwrap();
        assert_eq!((i.lead.as_str(), i.module.as_str()), ("pub ", "crate::a"));
        assert_eq!(i.names, ["B", "C as D"]);
        assert_eq!(
            render(Family::Rust, &i, "crate::b", &i.names[..1]),
            "pub use crate::b::B;"
        );
        let i = parse_py_from("from .a import (\n    x,\n    y as z,\n)", r).unwrap();
        assert_eq!(i.names, ["x", "y as z"]);
        let i = parse_js_import("import React, { useState, type X } from \"react\";", r).unwrap();
        assert_eq!(i.default.as_deref(), Some("React"));
        assert_eq!(i.names, ["useState", "type X"]);
        assert_eq!(entry_name("type X as Y"), "X");
        assert_eq!(
            render(Family::Js, &i, "preact", &i.names[..1]),
            "import React, { useState } from \"preact\";"
        );
    }
}
