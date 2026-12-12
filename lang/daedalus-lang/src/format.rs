//! Reformat File for Daedalus LS (`textDocument/formatting`): re-indents
//! lines from their block structure and trims trailing whitespace. No
//! external formatter runs.
//!
//! - Bracket languages (C family, Java, JS/TS, Rust, Go, C#, Swift, Dart,
//!   Zig, Kotlin, PHP, CSS, JSON, Clojure, Fennel): depth of unclosed
//!   `(`, `[`, `{` outside strings and comments; a line starting with a
//!   closer goes one level out.
//! - Keyword-block languages (Ruby, Lua, Luau, Elixir): `do` / `then` /
//!   `def` / `function` … open a block, `end` closes it; `else`-like lines
//!   sit at the opener's level. Brackets count too.
//! - Indentation-sensitive languages (Python, YAML, Haskell, OCaml, F#,
//!   Markdown, SQL, plain text): indentation is meaning, so only trailing
//!   whitespace is trimmed and tabs at line start become the unit.

use crate::language::Language;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Brackets,
    Keywords,
    Keep,
}

fn style(lang: Language) -> Style {
    use Language::*;
    match lang {
        Python | Markdown | Toml | PlainText | Html | Vue | Svelte | Shell => Style::Keep,
        Rust | Kotlin | Java | TypeScript | JavaScript | Go | C | Cpp | Json | Css | Scss
        | Less => Style::Brackets,
        Extra(_) => match lang.extra().map_or("", |e| e.id) {
            "ruby" | "lua" | "luau" | "elixir" | "crystal" => Style::Keywords,
            "csharp" | "swift" | "dart" | "zig" | "php" | "clojure" | "fennel" | "groovy"
            | "scala" | "d" | "v" | "odin" | "gleam" | "glsl" | "hack" | "haxe" | "jsonnet"
            | "racket" | "terraform" => Style::Brackets,
            _ => Style::Keep,
        },
    }
}

/// Words that open a block in keyword-block languages, at a line's start.
const OPEN_START: &[&str] = &[
    "def",
    "class",
    "module",
    "if",
    "unless",
    "while",
    "until",
    "for",
    "case",
    "begin",
    "function",
    "local function",
    "repeat",
    "defmodule",
    "defp",
    "defmacro",
    "defimpl",
    "defprotocol",
];
/// Lines starting with these close a block.
const CLOSE: &[&str] = &["end", "until"];
/// Lines starting with these sit one level out but keep the block open.
const MIDDLE: &[&str] = &[
    "else", "elsif", "elseif", "when", "rescue", "ensure", "catch", "after",
];

fn starts_word(line: &str, w: &str) -> bool {
    line.strip_prefix(w)
        .is_some_and(|r| r.is_empty() || !r.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
}

fn ends_word(line: &str, w: &str) -> bool {
    line.strip_suffix(w)
        .is_some_and(|r| r.is_empty() || r.ends_with(|c: char| !(c.is_alphanumeric() || c == '_')))
}

/// Code of a line with strings and the trailing comment blanked, for
/// counting brackets: (code, still inside a block comment at the end).
fn code_of(lang: Language, line: &str, mut in_block: bool) -> (String, bool) {
    let line_comment = lang.line_comment().unwrap_or("//");
    let block = lang.block_comment();
    let mut out = String::new();
    let mut quote: Option<char> = None;
    let mut i = 0;
    let b = line.as_bytes();
    while i < line.len() {
        let rest = &line[i..];
        if in_block {
            if let Some((_, close)) = block
                && rest.starts_with(close)
            {
                in_block = false;
                i += close.len();
                continue;
            }
        } else if let Some(q) = quote {
            if b[i] == b'\\' {
                i += 2;
                continue;
            }
            if rest.starts_with(q) {
                quote = None;
            }
        } else if rest.starts_with(line_comment) {
            break;
        } else if let Some((open, _)) = block
            && rest.starts_with(open)
        {
            in_block = true;
            i += open.len();
            continue;
        } else {
            let c = rest.chars().next().unwrap_or(' ');
            if c == '"'
                || (c == '\'' && !matches!(lang.extra().map(|e| e.id), Some("clojure" | "fennel")))
            {
                quote = Some(c);
            } else {
                out.push(c);
            }
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    (out, in_block)
}

/// `text` re-indented with `unit` per level ("    " or "\t"). Returns the
/// text unchanged in meaning: only leading and trailing whitespace moves.
pub fn reindent(lang: Language, text: &str, unit: &str) -> String {
    let style = style(lang);
    let mut out = String::with_capacity(text.len());
    let mut depth: i32 = 0;
    let mut in_block = false;
    let ends_newline = text.ends_with('\n');
    let lines: Vec<&str> = text.lines().collect();
    for (n, raw) in lines.iter().enumerate() {
        let line = raw.trim_end();
        let body = line.trim_start();
        if style == Style::Keep || in_block {
            // Keep the indentation; tabs at the start become the unit.
            let lead = &line[..line.len() - body.len()];
            out.push_str(&lead.replace('\t', unit));
            out.push_str(body);
            if style != Style::Keep {
                let (_, b) = code_of(lang, line, in_block);
                in_block = b;
            }
        } else if body.is_empty() {
            // Blank lines stay blank.
        } else {
            let (code, b) = code_of(lang, body, false);
            in_block = b;
            let code = code.trim();
            let closers = code
                .chars()
                .take_while(|c| matches!(c, ')' | ']' | '}'))
                .count() as i32;
            let mut level = depth - closers;
            if style == Style::Keywords
                && (CLOSE.iter().any(|w| starts_word(code, w))
                    || MIDDLE.iter().any(|w| starts_word(code, w)))
            {
                level -= 1;
            }
            for _ in 0..level.max(0) {
                out.push_str(unit);
            }
            out.push_str(body);
            for c in code.chars() {
                match c {
                    '(' | '[' | '{' => depth += 1,
                    ')' | ']' | '}' => depth -= 1,
                    _ => {}
                }
            }
            if style == Style::Keywords {
                let opens = ends_word(code, "do")
                    || ends_word(code, "then") && !CLOSE.iter().any(|w| ends_word(code, w))
                    || OPEN_START.iter().any(|w| starts_word(code, w))
                        && !ends_word(code, "end")
                        && !code.contains(" do:")
                        && !(starts_word(code, "def") && code.contains(", do:"))
                    || code.contains("function(") && !ends_word(code, "end");
                // `x = if cond then` / `y = case …` open too.
                let assigned = ["= if ", "= case ", "= begin", "= unless "]
                    .iter()
                    .any(|w| code.contains(w));
                if (opens || assigned) && !(starts_word(code, "if") && ends_word(code, "end")) {
                    depth += 1;
                }
                if CLOSE.iter().any(|w| starts_word(code, w)) {
                    depth -= 1;
                }
            }
            depth = depth.max(0);
        }
        if n + 1 < lines.len() || ends_newline {
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn extra(id: &str) -> Language {
        Language::every()
            .find(|l| l.extra().is_some_and(|e| e.id == id))
            .unwrap()
    }

    #[test]
    fn brackets_reindent() {
        let src = "fn main() {\nlet x = [\n1,\n2,\n];\n  if x { // {\n\t\tcall(\"}\");\n}   \n}\n";
        assert_eq!(
            reindent(Language::Rust, src, "    "),
            "fn main() {\n    let x = [\n        1,\n        2,\n    ];\n    if x { // {\n        call(\"}\");\n    }\n}\n"
        );
    }

    #[test]
    fn keyword_blocks_reindent() {
        let src = "class Maze\ndef carve(d)\nif d > 0\nx = 1\nelse\nx = 2\nend\nend\nend\n";
        assert_eq!(
            reindent(extra("ruby"), src, "  "),
            "class Maze\n  def carve(d)\n    if d > 0\n      x = 1\n    else\n      x = 2\n    end\n  end\nend\n"
        );
        let lua = "function carve(d)\nfor i = 1, d do\nprint(i)\nend\nreturn d\nend";
        assert_eq!(
            reindent(extra("lua"), lua, "  "),
            "function carve(d)\n  for i = 1, d do\n    print(i)\n  end\n  return d\nend"
        );
        let ex = "defmodule M do\ndef run, do: 1\ndef go(x) do\nx\nend\nend\n";
        assert_eq!(
            reindent(extra("elixir"), ex, "  "),
            "defmodule M do\n  def run, do: 1\n  def go(x) do\n    x\n  end\nend\n"
        );
    }

    #[test]
    fn indentation_languages_keep_their_indent() {
        let src = "def f():\n    if x:   \n\treturn 1\n";
        assert_eq!(
            reindent(Language::Python, src, "    "),
            "def f():\n    if x:\n    return 1\n"
        );
    }
}
