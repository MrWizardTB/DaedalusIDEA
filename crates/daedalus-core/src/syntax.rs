//! Tree-sitter parsing and highlighting.
//!
//! A [`Syntax`] owns the parse tree for one buffer. Edits recorded by the
//! buffer are applied incrementally, and highlighting queries only run over
//! the lines being drawn, so neither depends on file length.

use std::ops::Range;
use std::sync::OnceLock;

use ropey::Rope;
use tree_sitter::{
    InputEdit, Node, Parser, Point, Query, QueryCursor, StreamingIterator, TextProvider, Tree,
};

use crate::buffer::{ByteEdit, TextBuffer, TextPoint};
use crate::language::Language;

/// Highlight classes the theme assigns colours to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Highlight {
    #[default]
    Plain,
    Keyword,
    String,
    Comment,
    Function,
    Number,
    Type,
    Annotation,
    Constant,
}

impl Highlight {
    /// Map a tree-sitter capture name (`function.method`, `keyword`, …).
    pub fn from_capture(name: &str) -> Self {
        let head = name.split('.').next().unwrap_or(name);
        match (head, name) {
            (_, "constant.builtin" | "variable.builtin" | "boolean") => Self::Keyword,
            (
                "keyword" | "conditional" | "repeat" | "include" | "storageclass" | "exception",
                _,
            ) => Self::Keyword,
            ("string" | "character" | "escape", _) => Self::String,
            ("comment", _) => Self::Comment,
            ("function" | "method", _) => Self::Function,
            ("number" | "float", _) => Self::Number,
            ("type" | "constructor", _) => Self::Type,
            ("attribute" | "annotation" | "decorator" | "label" | "lifetime", _) => {
                Self::Annotation
            }
            ("constant", _) => Self::Constant,
            // Markdown block structure.
            ("text", "text.title") => Self::Keyword,
            ("text", "text.literal") => Self::String,
            ("text", "text.uri" | "text.reference") => Self::Constant,
            ("punctuation", "punctuation.special") => Self::Annotation,
            _ => Self::Plain,
        }
    }
}

struct LangConfig {
    language: tree_sitter::Language,
    query: Query,
    /// Highlight for each capture index of `query`.
    kinds: Vec<Highlight>,
}

fn build(language: tree_sitter::Language, sources: &[&str]) -> LangConfig {
    let source = sources.join("\n");
    let query = Query::new(&language, &source).expect("bundled highlight query is valid");
    let kinds = query
        .capture_names()
        .iter()
        .map(|n| Highlight::from_capture(n))
        .collect();
    LangConfig {
        language,
        query,
        kinds,
    }
}

fn config(lang: Language) -> Option<&'static LangConfig> {
    // One lazily built config per language, indexed like `Language::ALL`.
    static CONFIGS: [OnceLock<Option<LangConfig>>; Language::ALL.len()] =
        [const { OnceLock::new() }; Language::ALL.len()];
    let slot = Language::ALL.iter().position(|l| *l == lang)?;
    CONFIGS[slot].get_or_init(|| make_config(lang)).as_ref()
}

fn make_config(lang: Language) -> Option<LangConfig> {
    Some(match lang {
        Language::Rust => build(
            tree_sitter_rust::LANGUAGE.into(),
            &[
                include_str!("../queries/rust_extra.scm"),
                tree_sitter_rust::HIGHLIGHTS_QUERY,
            ],
        ),
        Language::Kotlin => build(
            tree_sitter_kotlin_ng::LANGUAGE.into(),
            &[include_str!("../queries/kotlin.scm")],
        ),
        Language::Java => build(
            tree_sitter_java::LANGUAGE.into(),
            &[tree_sitter_java::HIGHLIGHTS_QUERY],
        ),
        Language::Python => build(
            tree_sitter_python::LANGUAGE.into(),
            &[tree_sitter_python::HIGHLIGHTS_QUERY],
        ),
        Language::TypeScript => build(
            tree_sitter_typescript::LANGUAGE_TSX.into(),
            &[
                tree_sitter_typescript::HIGHLIGHTS_QUERY,
                include_str!("../queries/javascript_base.scm"),
            ],
        ),
        Language::JavaScript => build(
            tree_sitter_javascript::LANGUAGE.into(),
            &[
                tree_sitter_javascript::HIGHLIGHT_QUERY,
                tree_sitter_javascript::JSX_HIGHLIGHT_QUERY,
            ],
        ),
        Language::Go => build(
            tree_sitter_go::LANGUAGE.into(),
            &[tree_sitter_go::HIGHLIGHTS_QUERY],
        ),
        Language::C => build(
            tree_sitter_c::LANGUAGE.into(),
            &[tree_sitter_c::HIGHLIGHT_QUERY],
        ),
        // The C++ query only adds to the C one, as in the grammar repo.
        Language::Cpp => build(
            tree_sitter_cpp::LANGUAGE.into(),
            &[
                tree_sitter_cpp::HIGHLIGHT_QUERY,
                tree_sitter_c::HIGHLIGHT_QUERY,
            ],
        ),
        Language::Shell => build(
            tree_sitter_bash::LANGUAGE.into(),
            &[tree_sitter_bash::HIGHLIGHT_QUERY],
        ),
        // Keys first, so they win over the plain `@string` of the same node.
        Language::Json => build(
            tree_sitter_json::LANGUAGE.into(),
            &[
                "(pair key: (string) @constant)",
                tree_sitter_json::HIGHLIGHTS_QUERY,
            ],
        ),
        Language::Toml => build(
            tree_sitter_toml_ng::LANGUAGE.into(),
            &[
                "(bare_key) @constant\n(quoted_key) @constant",
                tree_sitter_toml_ng::HIGHLIGHTS_QUERY,
            ],
        ),
        Language::Markdown => build(
            tree_sitter_md::LANGUAGE.into(),
            &[tree_sitter_md::HIGHLIGHT_QUERY_BLOCK],
        ),
        Language::PlainText => return None,
    })
}

/// Feeds query predicates (`#eq?`, `#match?`) text straight from the rope.
struct RopeText<'a>(&'a Rope);

impl<'a> TextProvider<&'a [u8]> for RopeText<'a> {
    type I = std::iter::Map<ropey::iter::Chunks<'a>, fn(&'a str) -> &'a [u8]>;

    fn text(&mut self, node: Node) -> Self::I {
        let r = node.byte_range();
        let end = r.end.min(self.0.len_bytes());
        let start = r.start.min(end);
        self.0.byte_slice(start..end).chunks().map(str::as_bytes)
    }
}

pub struct Syntax {
    language: Language,
    parser: Parser,
    tree: Option<Tree>,
}

impl std::fmt::Debug for Syntax {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Syntax")
            .field("language", &self.language)
            .field("parsed", &self.tree.is_some())
            .finish()
    }
}

fn point(p: TextPoint) -> Point {
    Point::new(p.row, p.column)
}

impl Syntax {
    /// `None` for languages without a grammar.
    pub fn new(language: Language, buffer: &mut TextBuffer) -> Option<Self> {
        let cfg = config(language)?;
        let mut parser = Parser::new();
        parser.set_language(&cfg.language).ok()?;
        let mut s = Self {
            language,
            parser,
            tree: None,
        };
        buffer.take_edits();
        s.reparse(buffer.rope());
        Some(s)
    }

    pub fn language(&self) -> Language {
        self.language
    }

    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    /// Apply the buffer's pending edits and re-parse incrementally.
    pub fn update(&mut self, buffer: &mut TextBuffer) {
        let edits = buffer.take_edits();
        if edits.is_empty() {
            return;
        }
        if let Some(tree) = &mut self.tree {
            for e in &edits {
                tree.edit(&input_edit(e));
            }
        }
        self.reparse(buffer.rope());
    }

    fn reparse(&mut self, rope: &Rope) {
        let len = rope.len_bytes();
        let mut read = |byte: usize, _: Point| -> &[u8] {
            if byte >= len {
                return &[];
            }
            let (chunk, chunk_start, _, _) = rope.chunk_at_byte(byte);
            &chunk.as_bytes()[byte - chunk_start..]
        };
        self.tree = self
            .parser
            .parse_with_options(&mut read, self.tree.as_ref(), None);
    }

    /// Highlight classes for `lines` of `buffer`: one entry per line, holding
    /// one class per *byte* of that line (line break included).
    pub fn highlight_lines(&self, buffer: &TextBuffer, lines: Range<usize>) -> Vec<Vec<Highlight>> {
        let rope = buffer.rope();
        let lines = lines.start.min(rope.len_lines())..lines.end.min(rope.len_lines());
        let line_start: Vec<usize> = lines.clone().map(|l| rope.line_to_byte(l)).collect();
        let mut out: Vec<Vec<Highlight>> = lines
            .clone()
            .map(|l| vec![Highlight::Plain; rope.line(l).len_bytes()])
            .collect();
        let (Some(tree), Some(cfg)) = (&self.tree, config(self.language)) else {
            return out;
        };
        if out.is_empty() {
            return out;
        }
        // Winning capture per byte: (node length, pattern index); smaller wins.
        let mut rank: Vec<Vec<(usize, usize)>> = out
            .iter()
            .map(|l| vec![(usize::MAX, usize::MAX); l.len()])
            .collect();
        let range_start = line_start[0];
        let range_end = if lines.end < rope.len_lines() {
            rope.line_to_byte(lines.end)
        } else {
            rope.len_bytes()
        };

        let mut cursor = QueryCursor::new();
        cursor.set_byte_range(range_start..range_end);
        let mut captures = cursor.captures(&cfg.query, tree.root_node(), RopeText(rope));
        while let Some((m, idx)) = captures.next() {
            let cap = m.captures()[*idx];
            let kind = cfg.kinds[cap.index as usize];
            if kind == Highlight::Plain {
                continue;
            }
            let r = cap.node.byte_range();
            let key = (r.len(), m.pattern_index);
            let (s, e) = (r.start.max(range_start), r.end.min(range_end));
            if s >= e {
                continue;
            }
            // Walk the lines this capture covers.
            let first = line_start.partition_point(|&b| b <= s).saturating_sub(1);
            for li in first..out.len() {
                let ls = line_start[li];
                if ls >= e {
                    break;
                }
                let le = ls + out[li].len();
                let a = s.max(ls) - ls;
                let b = e.min(le) - ls;
                for byte in a..b {
                    if key < rank[li][byte] {
                        rank[li][byte] = key;
                        out[li][byte] = kind;
                    }
                }
            }
        }
        out
    }
}

fn input_edit(e: &ByteEdit) -> InputEdit {
    InputEdit {
        start_byte: e.start_byte,
        old_end_byte: e.old_end_byte,
        new_end_byte: e.new_end_byte,
        start_position: point(e.start),
        old_end_position: point(e.old_end),
        new_end_position: point(e.new_end),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds_of(lang: Language, src: &str, line: usize) -> Vec<(String, Highlight)> {
        let mut buf = TextBuffer::from_text(src);
        let syn = Syntax::new(lang, &mut buf).expect("grammar");
        let hl = &syn.highlight_lines(&buf, line..line + 1)[0];
        let text = buf.line(line).to_string();
        // Collapse into runs of (text, kind).
        let mut runs: Vec<(String, Highlight)> = Vec::new();
        for (i, c) in text.char_indices() {
            let k = hl[i];
            match runs.last_mut() {
                Some((s, lk)) if *lk == k => s.push(c),
                _ => runs.push((c.to_string(), k)),
            }
        }
        runs
    }

    fn kind_of(runs: &[(String, Highlight)], needle: &str) -> Highlight {
        runs.iter()
            .find(|(s, _)| s.trim() == needle)
            .map(|(_, k)| *k)
            .unwrap_or_else(|| panic!("{needle:?} not a run in {runs:?}"))
    }

    #[test]
    fn every_bundled_query_compiles() {
        for lang in Language::ALL {
            if lang != Language::PlainText {
                assert!(config(lang).is_some(), "{lang:?}");
            }
        }
        assert!(config(Language::PlainText).is_none());
    }

    #[test]
    fn new_languages_highlight() {
        let runs = kinds_of(Language::Java, "class A { int f() { return 1; } }\n", 0);
        assert_eq!(kind_of(&runs, "class"), Highlight::Keyword);
        assert_eq!(kind_of(&runs, "1"), Highlight::Number);
        let runs = kinds_of(Language::Go, "func main() { s := \"x\" }\n", 0);
        assert_eq!(kind_of(&runs, "func"), Highlight::Keyword);
        assert_eq!(kind_of(&runs, "\"x\""), Highlight::String);
        let runs = kinds_of(Language::Cpp, "#include <x>\nclass M { int n = 3; };\n", 1);
        assert_eq!(kind_of(&runs, "class"), Highlight::Keyword);
        let runs = kinds_of(Language::C, "int main(void) { return 0; }\n", 0);
        assert_eq!(kind_of(&runs, "main"), Highlight::Function);
        let runs = kinds_of(Language::JavaScript, "const x = () => 'a';\n", 0);
        assert_eq!(kind_of(&runs, "const"), Highlight::Keyword);
        let runs = kinds_of(Language::Json, "{\"name\": \"v\", \"n\": 2}\n", 0);
        assert_eq!(kind_of(&runs, "\"name\""), Highlight::Constant);
        assert_eq!(kind_of(&runs, "\"v\""), Highlight::String);
        let runs = kinds_of(Language::Toml, "edition = \"2021\" # c\n", 0);
        assert_eq!(kind_of(&runs, "edition"), Highlight::Constant);
        assert_eq!(kind_of(&runs, "# c"), Highlight::Comment);
        let runs = kinds_of(Language::Shell, "if [ -f x ]; then echo hi; fi\n", 0);
        assert_eq!(kind_of(&runs, "if"), Highlight::Keyword);
        let runs = kinds_of(Language::Markdown, "# Title\n", 0);
        assert_ne!(kind_of(&runs, "Title"), Highlight::Plain);
    }

    #[test]
    fn rust_highlights() {
        let runs = kinds_of(
            Language::Rust,
            "// hi\nfn main() { let n = 42; println!(\"x\"); }\n",
            1,
        );
        assert_eq!(kind_of(&runs, "fn"), Highlight::Keyword);
        assert_eq!(kind_of(&runs, "main"), Highlight::Function);
        assert_eq!(kind_of(&runs, "42"), Highlight::Number);
        assert_eq!(kind_of(&runs, "\"x\""), Highlight::String);
        let c = kinds_of(Language::Rust, "// hi\n", 0);
        assert_eq!(kind_of(&c, "// hi"), Highlight::Comment);
    }

    #[test]
    fn kotlin_highlights() {
        let src = crate::placeholder::file_text("ThreadSolver.kt");
        let runs = kinds_of(Language::Kotlin, src, 10);
        assert_eq!(kind_of(&runs, "fun"), Highlight::Keyword);
        assert_eq!(kind_of(&runs, "carve"), Highlight::Function);
        assert_eq!(kind_of(&runs, "42L"), Highlight::Number);
        let runs = kinds_of(Language::Kotlin, src, 5);
        assert_eq!(kind_of(&runs, "@JvmInline"), Highlight::Annotation);
    }

    #[test]
    fn python_and_typescript_highlights() {
        let runs = kinds_of(Language::Python, "def f(x):\n    return 'a'\n", 1);
        assert_eq!(kind_of(&runs, "return"), Highlight::Keyword);
        assert_eq!(kind_of(&runs, "'a'"), Highlight::String);
        let runs = kinds_of(Language::TypeScript, "const n: number = foo(1);\n", 0);
        assert_eq!(kind_of(&runs, "const"), Highlight::Keyword);
        assert_eq!(kind_of(&runs, "foo"), Highlight::Function);
        assert_eq!(kind_of(&runs, "1"), Highlight::Number);
    }

    #[test]
    fn multiline_comment_spans_lines() {
        let src = "/* a\n b */ fn x() {}\n";
        let runs = kinds_of(Language::Rust, src, 1);
        assert_eq!(kind_of(&runs, "b */"), Highlight::Comment);
        assert_eq!(kind_of(&runs, "fn"), Highlight::Keyword);
    }

    #[test]
    fn incremental_edits_keep_tree_in_sync() {
        let mut buf = TextBuffer::from_text("fn a() {}\n");
        let mut syn = Syntax::new(Language::Rust, &mut buf).unwrap();
        buf.set_cursor(buf.len_chars(), false);
        for c in "fn b() { let x = 1; }\n".chars() {
            buf.insert_at_cursor(&c.to_string());
            syn.update(&mut buf);
        }
        let incremental = syn.tree().unwrap().root_node().to_sexp();
        let mut fresh_buf = TextBuffer::from_text(&buf.rope().to_string());
        let fresh = Syntax::new(Language::Rust, &mut fresh_buf).unwrap();
        assert_eq!(incremental, fresh.tree().unwrap().root_node().to_sexp());
        buf.undo();
        syn.update(&mut buf);
        assert!(!syn.tree().unwrap().root_node().has_error());
    }
}
