//! The editor context sent with a question: bounded and privacy-aware.
//!
//! Only the active file contributes, and only these parts, in this order of
//! priority: the selection, the enclosing symbol, the imports, the file
//! outline. The total is cut to `max_context_chars` (by characters, lowest
//! priority first). Never the whole project, never another file, and
//! nothing but the selection from a file outside the project root or one
//! that looks like a secret (`.env`, keys).
//!
//! The source of symbols is a small trait, [`ContextSource`]: the editor
//! uses [`PsiSource`] (symbols and the enclosing chain from the tab's PSI,
//! `daedalus-psi-core`), which falls back to the tree-sitter outline
//! ([`LangSource`]) while the PSI is not built for the current text.

use std::ops::Range;
use std::path::{Path, PathBuf};

use daedalus_services::Language;
use daedalus_services::buffer::TextBuffer;
use daedalus_services::outline::{self, MemberKind};
use daedalus_services::syntax::Syntax;

/// A declaration in the active file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    /// "class", "function", "field".
    pub kind: &'static str,
    /// Signature or type ("solve(&self, from: Cell) -> Vec<Cell>").
    pub detail: String,
    /// Zero-based first and last line (inclusive).
    pub line: usize,
    pub end_line: usize,
    pub depth: usize,
}

/// What the context builder may read about the active editor.
pub trait ContextSource {
    fn project_root(&self) -> Option<&Path>;
    fn file_path(&self) -> Option<&Path>;
    fn language_name(&self) -> &str;
    fn line_count(&self) -> usize;
    /// Line `i` without its line break.
    fn line(&self, i: usize) -> String;
    /// Selected text and its zero-based line span, if any.
    fn selection(&self) -> Option<(String, Range<usize>)>;
    fn caret_line(&self) -> usize;
    /// Declarations in document order.
    fn symbols(&self) -> Vec<Symbol>;
}

/// [`ContextSource`] over an open editor: buffer + tree-sitter outline.
pub struct LangSource<'a> {
    pub root: Option<&'a Path>,
    pub path: Option<&'a Path>,
    pub language: Language,
    pub buffer: &'a TextBuffer,
    pub syntax: Option<&'a Syntax>,
}

impl ContextSource for LangSource<'_> {
    fn project_root(&self) -> Option<&Path> {
        self.root
    }

    fn file_path(&self) -> Option<&Path> {
        self.path
    }

    fn language_name(&self) -> &str {
        self.language.display_name()
    }

    fn line_count(&self) -> usize {
        self.buffer.len_lines()
    }

    fn line(&self, i: usize) -> String {
        if i >= self.buffer.len_lines() {
            return String::new();
        }
        self.buffer.line_content(i).to_string()
    }

    fn selection(&self) -> Option<(String, Range<usize>)> {
        let r = self.buffer.selection()?;
        if r.is_empty() {
            return None;
        }
        let text = self.buffer.selected_text()?;
        let first = self.buffer.line_col(r.start).line;
        let last = self.buffer.line_col(r.end).line;
        Some((text, first..last + 1))
    }

    fn caret_line(&self) -> usize {
        self.buffer.cursor_line_col().line
    }

    fn symbols(&self) -> Vec<Symbol> {
        let Some(syntax) = self.syntax else {
            return Vec::new();
        };
        outline::members(self.language, syntax, self.buffer.rope())
            .into_iter()
            .map(|m| Symbol {
                name: m.name,
                kind: match m.kind {
                    MemberKind::Class => "class",
                    MemberKind::Function => "function",
                    MemberKind::Field => "field",
                },
                detail: m.detail,
                line: m.line,
                end_line: m.end_line,
                depth: m.depth,
            })
            .collect()
    }
}

/// [`ContextSource`] over an open editor and its PSI (when current).
pub struct PsiSource<'a> {
    pub lang: LangSource<'a>,
    /// The tab's PSI for the buffer's current version, if built.
    pub psi: Option<&'a daedalus_psi_core::PsiFile>,
}

/// A declaration's head: its text up to the body (`{`, `:` + newline,
/// `=`), on one line, at most 160 chars.
fn head(text: &str) -> String {
    let first = text.lines().next().unwrap_or_default();
    let cut = first
        .find('{')
        .or_else(|| {
            first
                .trim_end()
                .ends_with(':')
                .then(|| first.trim_end().len() - 1)
        })
        .unwrap_or(first.len());
    first[..cut].trim().chars().take(160).collect()
}

/// Symbols of a PSI file in [`Symbol`] form.
pub fn psi_symbols(file: &daedalus_psi_core::PsiFile) -> Vec<Symbol> {
    use daedalus_psi_core::PsiKind;
    file.symbols()
        .into_iter()
        .map(|s| Symbol {
            kind: if s.kind.is_type() || matches!(s.kind, PsiKind::Module | PsiKind::Impl) {
                "class"
            } else if s.kind.is_callable() {
                "function"
            } else {
                "field"
            },
            detail: head(file.text_of(s.element)),
            line: file.line_of(s.range.start),
            end_line: file.line_of(s.range.end.saturating_sub(1).max(s.range.start)),
            depth: s.depth,
            name: s.name,
        })
        .collect()
}

impl ContextSource for PsiSource<'_> {
    fn project_root(&self) -> Option<&Path> {
        self.lang.project_root()
    }

    fn file_path(&self) -> Option<&Path> {
        self.lang.file_path()
    }

    fn language_name(&self) -> &str {
        self.lang.language_name()
    }

    fn line_count(&self) -> usize {
        self.lang.line_count()
    }

    fn line(&self, i: usize) -> String {
        self.lang.line(i)
    }

    fn selection(&self) -> Option<(String, Range<usize>)> {
        self.lang.selection()
    }

    fn caret_line(&self) -> usize {
        self.lang.caret_line()
    }

    fn symbols(&self) -> Vec<Symbol> {
        match self.psi {
            Some(f) => psi_symbols(f),
            None => self.lang.symbols(),
        }
    }
}

/// The context as sent, plus what it contains (shown in the AI window).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditorContext {
    /// Markdown text for the prompt; empty when nothing may be sent.
    pub text: String,
    /// Project-relative file name, when the file is in the project.
    pub file: Option<String>,
    /// "selection (12 lines)", "enclosing function solve", …
    pub parts: Vec<String>,
    /// Something was cut to fit `max_chars`.
    pub truncated: bool,
    /// Why parts were left out (outside the project, secret-looking file).
    pub notes: Vec<String>,
}

impl EditorContext {
    /// One line for the window: what was sent.
    pub fn summary(&self) -> String {
        let mut s = match &self.file {
            Some(f) => format!("{f}: "),
            None => String::new(),
        };
        if self.parts.is_empty() {
            s.push_str("no editor context");
        } else {
            s.push_str(&self.parts.join(", "));
        }
        s.push_str(&format!(" ({} chars", self.text.chars().count()));
        if self.truncated {
            s.push_str(", shortened");
        }
        s.push(')');
        for n in &self.notes {
            s.push_str(". ");
            s.push_str(n);
        }
        s
    }
}

/// File names never read for context (only an explicit selection is sent).
pub fn looks_secret(path: &Path) -> bool {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    name == ".env"
        || name.starts_with(".env.")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || name.starts_with("id_ecdsa")
        || name == ".netrc"
        || name == ".npmrc"
        || name == ".pypirc"
        || name == "credentials"
        || name.contains("secret")
        || matches!(
            ext.as_str(),
            "pem" | "key" | "p12" | "pfx" | "jks" | "keystore"
        )
}

/// The file's project-relative name if it lies inside the project root.
fn inside_project(root: Option<&Path>, file: Option<&Path>) -> Option<String> {
    let root = root?;
    let file = file?;
    let canon = |p: &Path| -> Option<PathBuf> { p.canonicalize().ok() };
    let (root, file) = (canon(root)?, canon(file)?);
    let rel = file.strip_prefix(&root).ok()?;
    if rel.as_os_str().is_empty() {
        return None;
    }
    Some(rel.to_string_lossy().replace('\\', "/"))
}

/// Line prefixes that bring names into a file.
const IMPORT_PREFIXES: &[&str] = &[
    "use ",
    "pub use ",
    "extern crate ",
    "mod ",
    "import ",
    "from ",
    "package ",
    "#include",
    "#import",
    "using ",
    "require ",
    "require(",
    "require_relative ",
    "const {",
    "library(",
    "open ",
];

fn import_lines(src: &dyn ContextSource) -> Vec<String> {
    let mut out = Vec::new();
    // Imports live near the top; stop looking after the first 200 lines.
    for i in 0..src.line_count().min(200) {
        let line = src.line(i);
        let t = line.trim_start();
        let is_import = IMPORT_PREFIXES.iter().any(|p| t.starts_with(p))
            || (t.starts_with("const ") || t.starts_with("let ") || t.starts_with("var "))
                && t.contains("require(");
        if is_import {
            out.push(line.trim_end().to_owned());
            if out.len() >= 60 {
                break;
            }
        }
    }
    out
}

fn lines(src: &dyn ContextSource, r: Range<usize>) -> String {
    r.map(|i| src.line(i)).collect::<Vec<_>>().join("\n")
}

/// Cut `s` to at most `n` characters (on a char boundary).
fn take_chars(s: &str, n: usize) -> (String, bool) {
    match s.char_indices().nth(n) {
        Some((i, _)) => (s[..i].to_owned(), true),
        None => (s.to_owned(), false),
    }
}

/// Build the context for the active editor within `max_chars`.
pub fn build(src: &dyn ContextSource, max_chars: usize) -> EditorContext {
    build_with(src, max_chars, true)
}

/// Only the selection, nothing else of the file (the user turned editor
/// context off).
pub fn selection_only(src: &dyn ContextSource, max_chars: usize) -> EditorContext {
    build_with(src, max_chars, false)
}

fn build_with(src: &dyn ContextSource, max_chars: usize, file_parts: bool) -> EditorContext {
    let mut ctx = EditorContext::default();
    let lang = src.language_name().to_owned();
    let selection = src.selection();
    let in_project = inside_project(src.project_root(), src.file_path());
    let secret = src.file_path().is_some_and(looks_secret);
    let may_read_file = file_parts && in_project.is_some() && !secret;
    // (No notes when the user turned file context off.)
    if file_parts && src.file_path().is_some() && in_project.is_none() {
        ctx.notes
            .push("The file is outside the project: only the selection is sent".into());
    } else if file_parts && secret {
        ctx.notes
            .push("The file looks like it holds secrets: only the selection is sent".into());
    }
    if may_read_file {
        ctx.file = in_project;
    }

    // Sections in priority order: (title, body, part label).
    let mut sections: Vec<(String, String, String)> = Vec::new();
    if let Some((text, span)) = &selection {
        sections.push((
            format!(
                "Selected code (lines {}–{})",
                span.start + 1,
                span.end.max(span.start + 1)
            ),
            text.clone(),
            format!("selection ({} lines)", span.len().max(1)),
        ));
    }
    if may_read_file {
        let symbols = src.symbols();
        let caret = selection
            .as_ref()
            .map(|(_, r)| r.start)
            .unwrap_or_else(|| src.caret_line());
        let chain = enclosing(&symbols, caret);
        if let Some(inner) = chain
            .iter()
            .rev()
            .find(|s| s.kind == "function")
            .or(chain.last())
        {
            let end = inner.end_line.min(inner.line + 400);
            let covered = selection
                .as_ref()
                .is_some_and(|(_, r)| r.start <= inner.line && inner.end_line < r.end);
            if !covered {
                sections.push((
                    format!(
                        "Enclosing {} `{}` (lines {}–{})",
                        inner.kind,
                        inner.name,
                        inner.line + 1,
                        end + 1
                    ),
                    lines(src, inner.line..end + 1),
                    format!("enclosing {} {}", inner.kind, inner.name),
                ));
            }
        } else if selection.is_none() {
            // No symbol around the caret: a few lines around it.
            let from = caret.saturating_sub(20);
            let to = (caret + 21).min(src.line_count());
            sections.push((
                format!("Code around the caret (lines {}–{})", from + 1, to),
                lines(src, from..to),
                "lines around the caret".into(),
            ));
        }
        let imports = import_lines(src);
        if !imports.is_empty() {
            sections.push((
                "Imports".into(),
                imports.join("\n"),
                format!("{} imports", imports.len()),
            ));
        }
        if !symbols.is_empty() {
            let outline: Vec<String> = symbols
                .iter()
                .take(300)
                .map(|s| {
                    format!(
                        "{}{} {}{} (line {})",
                        "  ".repeat(s.depth),
                        s.kind,
                        s.name,
                        if s.detail.is_empty() || s.detail == s.name {
                            String::new()
                        } else {
                            format!(": {}", s.detail)
                        },
                        s.line + 1
                    )
                })
                .collect();
            sections.push((
                "File outline".into(),
                outline.join("\n"),
                format!("outline ({} symbols)", symbols.len().min(300)),
            ));
        }
    }

    let mut budget = max_chars;
    let mut kept: Vec<(String, String)> = Vec::new();
    for (title, body, part) in sections {
        // Room for the heading and the fence.
        let overhead = title.chars().count() + lang.len() + 16;
        if budget <= overhead + 20 {
            ctx.truncated = true;
            break;
        }
        let (body, cut) = take_chars(&body, budget - overhead);
        ctx.truncated |= cut;
        budget -= overhead + body.chars().count();
        kept.push((title, body));
        ctx.parts
            .push(if cut { format!("{part}, cut") } else { part });
    }
    // Readable order: file facts first, then the code in question.
    let order = |t: &str| {
        if t.starts_with("Imports") {
            0
        } else if t.starts_with("File outline") {
            1
        } else if t.starts_with("Enclosing") || t.starts_with("Code around") {
            2
        } else {
            3
        }
    };
    kept.sort_by_key(|(t, _)| order(t));
    let mut text = String::new();
    if let Some(f) = &ctx.file {
        text.push_str(&format!("File: {f} ({lang})\n\n"));
    }
    for (title, body) in kept {
        let fence = if body.contains("```") { "````" } else { "```" };
        text.push_str(&format!(
            "### {title}\n{fence}{}\n{body}\n{fence}\n\n",
            lang.to_lowercase()
        ));
    }
    let (text, cut) = take_chars(text.trim_end(), max_chars);
    ctx.truncated |= cut;
    ctx.text = text;
    ctx
}

/// The symbols around `line`, outermost first.
fn enclosing(symbols: &[Symbol], line: usize) -> Vec<&Symbol> {
    let mut chain: Vec<&Symbol> = Vec::new();
    for s in symbols {
        if s.line <= line && line <= s.end_line {
            chain.retain(|c| c.depth < s.depth);
            chain.push(s);
        }
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed file with hand-made symbols (no parser needed).
    struct Fake {
        root: Option<PathBuf>,
        path: Option<PathBuf>,
        lines: Vec<String>,
        selection: Option<(String, Range<usize>)>,
        caret: usize,
        symbols: Vec<Symbol>,
    }

    impl ContextSource for Fake {
        fn project_root(&self) -> Option<&Path> {
            self.root.as_deref()
        }
        fn file_path(&self) -> Option<&Path> {
            self.path.as_deref()
        }
        fn language_name(&self) -> &str {
            "Rust"
        }
        fn line_count(&self) -> usize {
            self.lines.len()
        }
        fn line(&self, i: usize) -> String {
            self.lines.get(i).cloned().unwrap_or_default()
        }
        fn selection(&self) -> Option<(String, Range<usize>)> {
            self.selection.clone()
        }
        fn caret_line(&self) -> usize {
            self.caret
        }
        fn symbols(&self) -> Vec<Symbol> {
            self.symbols.clone()
        }
    }

    fn project() -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("daedalus-ai-ctx-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let file = dir.join("src/main.rs");
        std::fs::write(&file, "x").unwrap();
        (dir, file)
    }

    fn sample(root: Option<PathBuf>, path: Option<PathBuf>) -> Fake {
        let lines: Vec<String> = [
            "use std::collections::HashMap;",
            "use crate::maze::Cell;",
            "",
            "pub struct Maze {",
            "    pub width: usize,",
            "}",
            "",
            "impl Maze {",
            "    pub fn solve(&self) -> Vec<Cell> {",
            "        let mut seen = HashMap::new();",
            "        vec![]",
            "    }",
            "}",
        ]
        .map(String::from)
        .to_vec();
        let sym = |name: &str, kind, line, end_line, depth| Symbol {
            name: name.into(),
            kind,
            detail: String::new(),
            line,
            end_line,
            depth,
        };
        Fake {
            root,
            path,
            lines,
            selection: None,
            caret: 9,
            symbols: vec![
                sym("Maze", "class", 3, 5, 0),
                sym("width", "field", 4, 4, 1),
                sym("Maze", "class", 7, 12, 0),
                sym("solve", "function", 8, 11, 1),
            ],
        }
    }

    #[test]
    fn enclosing_symbol_imports_and_outline_inside_the_project() {
        let (root, file) = project();
        let src = sample(Some(root), Some(file));
        let ctx = build(&src, 10_000);
        assert_eq!(ctx.file.as_deref(), Some("src/main.rs"));
        assert!(
            ctx.text.contains("Enclosing function `solve`"),
            "{}",
            ctx.text
        );
        assert!(ctx.text.contains("let mut seen = HashMap::new();"));
        assert!(ctx.text.contains("use crate::maze::Cell;"));
        assert!(ctx.text.contains("File outline"));
        assert!(!ctx.text.contains("/tmp"), "no absolute paths");
        assert!(!ctx.truncated);
    }

    #[test]
    fn stays_within_the_budget_and_keeps_the_selection() {
        let (root, file) = project();
        let mut src = sample(Some(root), Some(file));
        let big = "é".repeat(5000);
        src.selection = Some((big.clone(), 9..10));
        let ctx = build(&src, 800);
        assert!(ctx.text.chars().count() <= 800);
        assert!(ctx.truncated);
        assert!(ctx.text.contains("Selected code"));
        assert!(ctx.parts[0].starts_with("selection"));
        // Lower priorities were dropped, not the selection.
        assert!(!ctx.text.contains("File outline"));
    }

    #[test]
    fn files_outside_the_project_send_only_the_selection() {
        let (root, _) = project();
        let outside =
            std::env::temp_dir().join(format!("daedalus-ai-out-{}.rs", std::process::id()));
        std::fs::write(&outside, "x").unwrap();
        let mut src = sample(Some(root.join("src")), Some(outside));
        assert!(build(&src, 10_000).text.is_empty());
        src.selection = Some(("let x = 1;".into(), 2..3));
        let ctx = build(&src, 10_000);
        assert!(ctx.text.contains("let x = 1;"));
        assert!(!ctx.text.contains("HashMap"));
        assert!(ctx.file.is_none());
        assert!(!ctx.notes.is_empty());
        // No project at all: the same.
        let src = sample(None, Some(PathBuf::from("/etc/hosts")));
        assert!(build(&src, 10_000).text.is_empty());
    }

    #[test]
    fn selection_only_sends_nothing_else() {
        let (root, file) = project();
        let mut src = sample(Some(root), Some(file));
        assert!(selection_only(&src, 10_000).text.is_empty());
        src.selection = Some(("vec![]".into(), 10..11));
        let ctx = selection_only(&src, 10_000);
        assert!(ctx.text.contains("vec![]"));
        assert!(!ctx.text.contains("HashMap") && !ctx.text.contains("outline"));
        assert!(ctx.file.is_none());
    }

    #[test]
    fn psi_symbols_give_heads_spans_and_depths() {
        let _g = daedalus_services::edition::all_languages();
        let src = "pub struct Maze {\n    w: u32,\n}\nimpl Maze {\n    pub fn solve(&self) -> u32 {\n        1\n    }\n}\n";
        let f = daedalus_psi_parser::parse(Language::Rust, src);
        let syms = psi_symbols(&f);
        let solve = syms.iter().find(|s| s.name == "solve").expect("solve");
        assert_eq!(solve.kind, "function");
        assert_eq!(solve.detail, "pub fn solve(&self) -> u32");
        assert_eq!((solve.line, solve.end_line, solve.depth), (4, 6, 1));
        let maze = syms.iter().find(|s| s.name == "Maze").unwrap();
        assert_eq!((maze.kind, maze.line, maze.end_line), ("class", 0, 2));
        // The enclosing chain at the caret comes from these symbols.
        let chain: Vec<&str> = enclosing(&syms, 5)
            .iter()
            .map(|s| s.name.as_str())
            .collect();
        assert!(chain.ends_with(&["solve"]), "{chain:?}");
    }

    #[test]
    fn secret_looking_files_are_not_read() {
        let (root, _) = project();
        let env = root.join(".env");
        std::fs::write(&env, "TOKEN=x").unwrap();
        let src = sample(Some(root), Some(env));
        let ctx = build(&src, 10_000);
        assert!(ctx.text.is_empty());
        assert!(looks_secret(Path::new("certs/server.pem")));
        assert!(looks_secret(Path::new(".env.local")));
        assert!(!looks_secret(Path::new("src/env.rs")));
    }
}
