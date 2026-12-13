//! # daedalus-psi-refactor
//!
//! Refactorings on PSI. Each returns a [`RefactorPlan`]: the byte edits
//! of every file it touches, shown as a diff before anything is applied
//! (the editor applies the current file as one undo step and writes
//! closed files all-or-nothing).
//!
//! - [`rename`]: parameters and locals by scope (`daedalus-psi-resolve`,
//!   exact); a file-level symbol in this file and, with a [`Project`], in
//!   every indexed file by spelling (heuristic: every hit is listed in the
//!   preview for review).
//! - [`extract_variable`]: the selected expression into
//!   `let` / `const` / `val` / `var` / `:=` / `=` before its statement
//!   (Rust, JavaScript, TypeScript, Python, Go, Java, Kotlin, C++, PHP).
//! - [`extract_function`]: the selected statements into a new function
//!   after the enclosing top-level item (Rust, Python, JavaScript,
//!   TypeScript). Parameters are the free variables read inside, the
//!   result the variables declared inside and read after. Limits: no
//!   `return` / `break` / `continue` / `?` / `await` / `yield` inside, no
//!   assignment to outer variables, no `self` / `this`; Rust parameter
//!   types are copied from their declarations when written there, else
//!   left as `_` for you to fill in, and arguments are passed by value.
//! - [`move_symbol`]: a top-level item to another existing file of the
//!   project (Rust, Python, JavaScript, TypeScript), fixing imports in the
//!   source, the destination and every indexed importer (heuristic: by
//!   module path and name; see `moving.rs`).

use std::path::{Path, PathBuf};

use daedalus_lang::Language;
use daedalus_psi_core::{PsiElement, PsiFile, PsiKind, PsiScope, TextRange};
use daedalus_psi_index::StubIndex;

/// Edits of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileChange {
    /// `None`: the file being edited; else a path relative to the project
    /// root.
    pub path: Option<PathBuf>,
    /// Non-overlapping byte ranges of that file's text, and new text.
    pub edits: Vec<(TextRange, String)>,
    /// The file's text the edits were computed for.
    pub text: String,
}

/// What a refactoring would change.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefactorPlan {
    pub title: String,
    pub changes: Vec<FileChange>,
    /// Shown above the preview (heuristic matches, limits).
    pub notes: Vec<String>,
    /// Matches were found by name, not resolved.
    pub heuristic: bool,
    /// What to select in the current file afterwards (bytes of the new
    /// text), e.g. the new variable's name.
    pub select: Option<TextRange>,
}

impl RefactorPlan {
    pub fn places(&self) -> usize {
        self.changes.iter().map(|c| c.edits.len()).sum()
    }
}

/// The project around the file, for renames across files.
pub struct Project<'a> {
    pub root: &'a Path,
    pub index: &'a StubIndex,
    /// This file, relative to `root` (skipped: it is the current file).
    pub this: Option<&'a Path>,
    /// Text of a file open in the editor (absolute path), unsaved changes
    /// included; `None` reads the disk.
    pub open_text: &'a dyn Fn(&Path) -> Option<String>,
}

/// Apply byte edits to `text`.
pub fn apply(text: &str, edits: &[(TextRange, String)]) -> String {
    let mut edits = edits.to_vec();
    edits.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    let mut s = text.to_owned();
    for (r, new) in edits {
        s.replace_range(r.as_range(), &new);
    }
    s
}

fn language_of(file: &PsiFile) -> Language {
    Language::every()
        .find(|l| l.display_name() == file.language())
        .unwrap_or(Language::PlainText)
}

fn current(file: &PsiFile, edits: Vec<(TextRange, String)>) -> FileChange {
    FileChange {
        path: None,
        edits,
        text: file.text().to_owned(),
    }
}

// ---- rename ---------------------------------------------------------------

/// Same-named identifiers of `file` that are not a local of their own
/// (parameters and locals of the same name are other things).
fn non_local_uses(file: &PsiFile, name: &str) -> Vec<TextRange> {
    file.elements()
        .filter(|e| file.kind(*e) == PsiKind::Identifier && file.name(*e) == Some(name))
        .filter(|e| {
            !daedalus_psi_resolve::resolve_local(file, *e)
                .is_some_and(|t| file.kind(t) == PsiKind::Identifier)
        })
        .map(|e| file.range(e))
        .collect()
}

/// Rename the symbol at byte `offset` to `new_name`.
pub fn rename(
    file: &PsiFile,
    offset: u32,
    new_name: &str,
    project: Option<&Project<'_>>,
) -> Result<RefactorPlan, String> {
    let lang = language_of(file);
    let ident = file
        .identifier_at(offset)
        .ok_or("Put the caret on a name to rename")?;
    let old = file.name(ident).unwrap_or_default().to_owned();
    let new_name = new_name.trim();
    if new_name == old {
        return Err("The new name is the same".into());
    }
    if !daedalus_lang::ls_nav::valid_identifier(lang, new_name) {
        return Err(format!("'{new_name}' is not a valid name"));
    }
    let target = daedalus_psi_resolve::resolve_local(file, ident);
    let local = target.is_some_and(|t| file.kind(t) == PsiKind::Identifier);
    if let Some(t) = target.filter(|_| local) {
        // A parameter or local: exact, within its scope.
        let scope = file.binding_scope(t).unwrap_or(PsiElement::ROOT);
        let inner = file
            .descendants(scope)
            .any(|d| file.is_binding(d) && file.name(d) == Some(new_name));
        let clash = inner
            || PsiScope::new(file, scope)
                .chain()
                .take_while(|s| !file.kind(s.element()).is_container())
                .any(|s| s.lookup(new_name, file.range(t).start).is_some());
        if clash {
            return Err(format!("'{new_name}' is already declared here"));
        }
        let edits = daedalus_psi_resolve::find_usages(file, t)
            .into_iter()
            .map(|u| (u.range, new_name.to_owned()))
            .collect();
        return Ok(RefactorPlan {
            title: format!("Rename {old} → {new_name}"),
            changes: vec![current(file, edits)],
            notes: Vec::new(),
            heuristic: false,
            select: None,
        });
    }
    // A declaration of this file, or a name from elsewhere: by spelling.
    let mut changes = vec![current(
        file,
        non_local_uses(file, &old)
            .into_iter()
            .map(|r| (r, new_name.to_owned()))
            .collect(),
    )];
    let mut notes = Vec::new();
    if let Some(p) = project {
        for (rel, _) in p.index.files() {
            if Some(rel) == p.this {
                continue;
            }
            let abs = p.root.join(rel);
            let Some(text) = (p.open_text)(&abs).or_else(|| std::fs::read_to_string(&abs).ok())
            else {
                continue;
            };
            if !text.contains(old.as_str()) {
                continue;
            }
            let other = daedalus_psi_parser::parse(Language::from_path(rel), &text);
            let edits: Vec<(TextRange, String)> = non_local_uses(&other, &old)
                .into_iter()
                .map(|r| (r, new_name.to_owned()))
                .collect();
            if !edits.is_empty() {
                changes.push(FileChange {
                    path: Some(rel.to_path_buf()),
                    edits,
                    text,
                });
            }
        }
        changes[1..].sort_by(|a, b| a.path.cmp(&b.path));
        if changes.len() > 1 {
            notes.push(format!(
                "{old} is matched by name in {} other file(s), not by imports: review every change",
                changes.len() - 1
            ));
        }
    } else {
        notes.push("Only this file: the project index is not ready".into());
    }
    Ok(RefactorPlan {
        title: format!("Rename {old} → {new_name}"),
        changes,
        notes,
        heuristic: true,
        select: None,
    })
}

// ---- shared ---------------------------------------------------------------

fn is_statement_list(file: &PsiFile, e: PsiElement) -> bool {
    file.kind(e) == PsiKind::Block
        || file.raw_kind(e) == "statement_list"
        || file.kind(e) == PsiKind::File
}

/// The statement holding `e`: its highest ancestor below a block; `None`
/// at file level outside any function.
fn statement_of(file: &PsiFile, e: PsiElement) -> Option<PsiElement> {
    let mut s = e;
    while let Some(p) = file.parent(s) {
        if is_statement_list(file, p) {
            return file
                .ancestors(s)
                .any(|a| file.kind(a).is_callable())
                .then_some(s);
        }
        s = p;
    }
    None
}

fn line_start(text: &str, at: u32) -> u32 {
    text[..at as usize].rfind('\n').map_or(0, |i| i as u32 + 1)
}

fn indent_at(text: &str, at: u32) -> String {
    let ls = line_start(text, at) as usize;
    text[ls..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect()
}

/// `sel` without surrounding whitespace.
fn trimmed(text: &str, sel: TextRange) -> TextRange {
    let s = &text[sel.as_range()];
    let lead = s.len() - s.trim_start().len();
    let trail = s.len() - s.trim_end().len();
    TextRange::new(
        sel.start + lead as u32,
        (sel.end - trail as u32).max(sel.start + lead as u32),
    )
}

// ---- extract variable -----------------------------------------------------

fn declaration(lang: Language, name: &str, expr: &str) -> Option<(String, usize)> {
    use Language::*;
    let (prefix, suffix) = match lang {
        Rust => ("let ", ";"),
        JavaScript | TypeScript => ("const ", ";"),
        Python => ("", ""),
        Go => ("", ""),
        Java => ("var ", ";"),
        Kotlin => ("val ", ""),
        Cpp => ("auto ", ";"),
        _ if daedalus_lang::syntax::is_php(lang) => ("$", ";"),
        _ => return None,
    };
    let op = if lang == Go { " := " } else { " = " };
    Some((format!("{prefix}{name}{op}{expr}{suffix}"), prefix.len()))
}

fn reference(lang: Language, name: &str) -> String {
    if daedalus_lang::syntax::is_php(lang) {
        format!("${name}")
    } else {
        name.to_owned()
    }
}

/// Extract the expression selected by `sel` (bytes) into a variable.
pub fn extract_variable(
    file: &PsiFile,
    sel: TextRange,
    name: &str,
) -> Result<RefactorPlan, String> {
    let lang = language_of(file);
    let text = file.text();
    if !daedalus_lang::ls_nav::valid_identifier(lang, name) {
        return Err(format!("'{name}' is not a valid name"));
    }
    let sel = trimmed(text, sel);
    if sel.is_empty() {
        return Err("Select an expression to extract".into());
    }
    let expr = file
        .ancestors_and_self(file.covering_element(sel))
        .find(|e| file.range(*e) == sel)
        .ok_or("Select a whole expression")?;
    let k = file.kind(expr);
    let raw = file.raw_kind(expr);
    if k.is_declaration()
        || k.is_scope()
        || matches!(k, PsiKind::Comment | PsiKind::Import)
        || file.is_binding(expr)
        || raw.contains("statement")
        || raw.contains("declaration")
    {
        return Err("Select an expression, not a statement or declaration".into());
    }
    let stmt = statement_of(file, expr).ok_or("Only expressions inside a function body")?;
    if stmt == expr {
        return Err("Select an expression, not a whole statement".into());
    }
    // A name bound inside the statement before the expression would be
    // out of scope above it (`for x in … { f(x) }` on one line).
    let s_start = file.range(stmt).start;
    for id in file.descendants(expr).chain([expr]) {
        if file.kind(id) != PsiKind::Identifier {
            continue;
        }
        if let Some(b) = daedalus_psi_resolve::resolve_local(file, id)
            && file.kind(b) == PsiKind::Identifier
            && file.range(b).start >= s_start
        {
            return Err(format!(
                "The expression uses '{}', declared inside the statement",
                file.name(b).unwrap_or_default()
            ));
        }
    }
    let (decl, prefix) = declaration(lang, name, file.text_of(expr)).ok_or_else(|| {
        format!(
            "Extract Variable is not available for {}",
            lang.display_name()
        )
    })?;
    let ls = line_start(text, s_start);
    // The statement starts its line: a line above it; else (`{ g(x); }`
    // on one line) just before it.
    let (at, lead, insert) = if text[ls as usize..s_start as usize].trim().is_empty() {
        let indent = indent_at(text, s_start);
        (ls, indent.len(), format!("{indent}{decl}\n"))
    } else {
        (s_start, 0, format!("{decl} "))
    };
    let name_at = at + lead as u32 + prefix as u32;
    Ok(RefactorPlan {
        title: format!("Extract Variable {name}"),
        changes: vec![current(
            file,
            vec![(TextRange::empty(at), insert), (sel, reference(lang, name))],
        )],
        notes: Vec::new(),
        heuristic: false,
        select: Some(TextRange::new(name_at, name_at + name.len() as u32)),
    })
}

// ---- extract function -----------------------------------------------------

/// The declared type of an outer binding, when its declaration writes one.
fn written_type(file: &PsiFile, binding: PsiElement) -> Option<String> {
    let decl = file.parent(binding)?;
    let k = file.kind(decl);
    if !matches!(k, PsiKind::Parameter | PsiKind::Variable) {
        return None;
    }
    let t = file.text_of(decl);
    let after = t.split_once(':')?.1;
    let ty = after.split('=').next()?.trim();
    (!ty.is_empty()).then(|| ty.to_owned())
}

fn indent_unit(text: &str) -> String {
    let min = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start_matches(' ').len())
        .filter(|n| *n > 0)
        .min()
        .unwrap_or(4);
    " ".repeat(if min == 2 { 2 } else { 4 })
}

/// Extract the statements selected by `sel` into a function `name`.
pub fn extract_function(
    file: &PsiFile,
    sel: TextRange,
    name: &str,
) -> Result<RefactorPlan, String> {
    let lang = language_of(file);
    use Language::*;
    if !matches!(lang, Rust | Python | JavaScript | TypeScript) {
        return Err(format!(
            "Extract Function is available for Rust, Python, JavaScript and TypeScript, not {}",
            lang.display_name()
        ));
    }
    if !daedalus_lang::ls_nav::valid_identifier(lang, name) {
        return Err(format!("'{name}' is not a valid name"));
    }
    let text = file.text();
    let sel = trimmed(text, sel);
    // The statement list whose children the selection covers exactly.
    let list = file
        .ancestors_and_self(file.covering_element(sel))
        .find(|e| is_statement_list(file, *e) && file.kind(*e) != PsiKind::File)
        .ok_or("Select whole statements inside a function")?;
    let stmts: Vec<PsiElement> = file
        .children(list)
        .filter(|c| sel.contains_range(file.range(*c)))
        .collect();
    let (Some(first), Some(last)) = (stmts.first(), stmts.last()) else {
        return Err("Select whole statements inside a function".into());
    };
    if file.range(*first).start != sel.start || file.range(*last).end != sel.end {
        return Err(
            "Select whole statements (from the start of the first to the end of the last)".into(),
        );
    }
    let func = file
        .ancestors(list)
        .find(|a| file.kind(*a).is_callable())
        .ok_or("Select statements inside a function")?;
    let inside = |e: PsiElement| sel.contains_range(file.range(e));
    // Control flow that would leave the new function.
    for s in &stmts {
        for d in file.descendants(*s).chain([*s]) {
            let k = file.raw_kind(d);
            let nested_fn = file
                .ancestors(d)
                .take_while(|a| a != s)
                .any(|a| file.kind(a).is_callable());
            if nested_fn {
                continue;
            }
            if k.starts_with("return")
                || k.starts_with("break")
                || k.starts_with("continue")
                || k.contains("yield")
                || k.contains("await")
                || k == "try_expression"
            {
                return Err(
                    "The selection returns, breaks, continues, awaits or uses `?`: not extractable"
                        .into(),
                );
            }
            if matches!(file.text_of(d), "self" | "this") && file.kind(d) != PsiKind::StringLiteral
                || k == "self"
                || k == "this"
            {
                return Err(
                    "The selection uses self / this: extract a method instead (not available yet)"
                        .into(),
                );
            }
        }
    }
    // Parameters: outer locals read inside; results: locals declared
    // inside and read after.
    let mut params: Vec<PsiElement> = Vec::new();
    for s in &stmts {
        for d in file.descendants(*s) {
            if file.kind(d) != PsiKind::Identifier || file.is_binding(d) {
                continue;
            }
            let Some(b) = daedalus_psi_resolve::resolve_local(file, d) else {
                continue;
            };
            if file.kind(b) != PsiKind::Identifier || inside(b) || !file.is_within(b, func) {
                continue;
            }
            // Assigned here? (`x = …`, `x += …`)
            let assigned = file.parent(d).is_some_and(|p| {
                file.raw_kind(p).contains("assignment") && file.first_child(p) == Some(d)
            });
            if assigned {
                return Err(format!(
                    "The selection assigns to '{}', declared outside it",
                    file.name(d).unwrap_or_default()
                ));
            }
            if !params.contains(&b) {
                params.push(b);
            }
        }
    }
    // `x = …` on an outer variable (PSI marks assignment targets as
    // bindings, so look for an earlier binding of the name outside).
    if lang != Python {
        for d in stmts.iter().flat_map(|s| file.descendants(*s)) {
            let target = file.parent(d).is_some_and(|p| {
                file.raw_kind(p).contains("assignment") && file.first_child(p) == Some(d)
            });
            if !target || file.kind(d) != PsiKind::Identifier {
                continue;
            }
            let name = file.name(d);
            let outer = file.descendants(func).any(|b| {
                file.is_binding(b)
                    && b != d
                    && !inside(b)
                    && file.name(b) == name
                    && file.range(b).start < sel.start
            });
            if outer {
                return Err(format!(
                    "The selection assigns to '{}', declared outside it",
                    name.unwrap_or_default()
                ));
            }
        }
    }
    let mut results: Vec<PsiElement> = Vec::new();
    for b in stmts
        .iter()
        .flat_map(|s| file.descendants(*s))
        .filter(|d| file.is_binding(*d))
    {
        let used_after = file
            .descendants(func)
            .filter(|e| file.range(*e).start >= sel.end && file.kind(*e) == PsiKind::Identifier)
            .any(|e| {
                daedalus_psi_resolve::resolve_local(file, e) == Some(b)
                    || lang == Python && file.name(e) == file.name(b)
            });
        if used_after && !results.iter().any(|r| file.name(*r) == file.name(b)) {
            results.push(b);
        }
    }
    let pname = |b: &PsiElement| file.name(*b).unwrap_or_default().to_owned();
    let args: Vec<String> = params.iter().map(pname).collect();
    let outs: Vec<String> = results.iter().map(pname).collect();
    let unit = indent_unit(text);
    // Body: the selected lines, re-indented one level.
    let first_line = line_start(text, sel.start);
    let old_indent = indent_at(text, sel.start);
    let body: String = text[first_line as usize..sel.end as usize]
        .lines()
        .map(|l| {
            let l = l
                .strip_prefix(old_indent.as_str())
                .unwrap_or(l.trim_start());
            if l.is_empty() {
                "\n".to_owned()
            } else {
                format!("{unit}{l}\n")
            }
        })
        .collect();
    let call = format!("{name}({})", args.join(", "));
    let (call_stmt, func_text) = match lang {
        Rust => {
            let ps: Vec<String> = params
                .iter()
                .map(|b| {
                    format!(
                        "{}: {}",
                        pname(b),
                        written_type(file, *b).unwrap_or("_".into())
                    )
                })
                .collect();
            let (ret, tail, call_stmt) = match outs.len() {
                0 => (String::new(), String::new(), format!("{call};")),
                1 => {
                    let ty = written_type(file, results[0]).unwrap_or("_".into());
                    (
                        format!(" -> {ty}"),
                        format!("{unit}{}\n", outs[0]),
                        format!("let {} = {call};", outs[0]),
                    )
                }
                _ => {
                    let tys: Vec<String> = results
                        .iter()
                        .map(|b| written_type(file, *b).unwrap_or("_".into()))
                        .collect();
                    (
                        format!(" -> ({})", tys.join(", ")),
                        format!("{unit}({})\n", outs.join(", ")),
                        format!("let ({}) = {call};", outs.join(", ")),
                    )
                }
            };
            (
                call_stmt,
                format!("\n\nfn {name}({}){ret} {{\n{body}{tail}}}", ps.join(", ")),
            )
        }
        Python => {
            let (tail, call_stmt) = match outs.len() {
                0 => (String::new(), call.clone()),
                _ => (
                    format!("{unit}return {}\n", outs.join(", ")),
                    format!("{} = {call}", outs.join(", ")),
                ),
            };
            (
                call_stmt,
                format!("\n\n\ndef {name}({}):\n{body}{tail}", args.join(", ")),
            )
        }
        _ => {
            let (tail, call_stmt) = match outs.len() {
                0 => (String::new(), format!("{call};")),
                1 => (
                    format!("{unit}return {};\n", outs[0]),
                    format!("const {} = {call};", outs[0]),
                ),
                _ => (
                    format!("{unit}return [{}];\n", outs.join(", ")),
                    format!("const [{}] = {call};", outs.join(", ")),
                ),
            };
            (
                call_stmt,
                format!(
                    "\n\nfunction {name}({}) {{\n{body}{tail}}}",
                    args.join(", ")
                ),
            )
        }
    };
    // After the top-level item holding the selection.
    let top = file
        .ancestors_and_self(func)
        .find(|a| file.parent(*a) == Some(PsiElement::ROOT))
        .unwrap_or(func);
    let end = file.range(top).end;
    let func_text = if lang == Python {
        func_text.trim_end_matches('\n').to_owned()
    } else {
        func_text
    };
    let mut notes = Vec::new();
    if lang == Rust
        && (params
            .iter()
            .chain(&results)
            .any(|b| written_type(file, *b).is_none()))
    {
        notes.push("Some types are not written in the code: replace each `_` with the type".into());
    }
    if lang == Rust && !params.is_empty() {
        notes.push(
            "Arguments are passed by value: add `&` / `&mut` where the value is used afterwards"
                .into(),
        );
    }
    Ok(RefactorPlan {
        title: format!("Extract Function {name}"),
        changes: vec![current(
            file,
            vec![(sel, call_stmt), (TextRange::empty(end), func_text)],
        )],
        notes,
        heuristic: false,
        select: None,
    })
}

mod moving;
pub use moving::move_symbol;

#[cfg(test)]
mod tests;
