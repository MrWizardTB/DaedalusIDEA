//! A lexical PSI for languages without a grammar in this build, so every
//! edition gets element queries, structural selection and a heuristic
//! outline: bracket groups become `Block`s, words `Identifier`s, quoted
//! text `StringLiteral`s and comments `Comment`s; a line that starts with
//! a declaration keyword (`def`, `function`, `class`, …) becomes a
//! declaration spanning its indented body or its bracket block.
//! Heuristic by nature: it never fails, it can be wrong.

use crate::file::{PsiBuilder, PsiFile};
use crate::kind::PsiKind;
use crate::range::TextRange;

/// Comment syntax of the language (from `daedalus_lang::Language`).
#[derive(Clone, Copy, Debug, Default)]
pub struct LexicalSyntax<'a> {
    pub line_comment: Option<&'a str>,
    pub block_comment: Option<(&'a str, &'a str)>,
}

/// Modifiers skipped before a declaration keyword.
const MODIFIERS: &[&str] = &[
    "pub",
    "public",
    "private",
    "protected",
    "internal",
    "static",
    "export",
    "async",
    "local",
    "abstract",
    "final",
    "open",
    "data",
    "sealed",
    "override",
    "inline",
    "partial",
    "virtual",
    "global",
];

fn keyword_kind(word: &str) -> Option<PsiKind> {
    Some(match word {
        "def" | "fn" | "func" | "function" | "fun" | "sub" | "proc" | "procedure" | "method"
        | "defn" | "defun" | "subroutine" => PsiKind::Function,
        "class" | "object" => PsiKind::Class,
        "module" | "namespace" | "package" => PsiKind::Module,
        "struct" | "record" | "type" => PsiKind::Struct,
        "enum" => PsiKind::Enum,
        "trait" | "interface" | "protocol" => PsiKind::Interface,
        _ => return None,
    })
}

struct Interval {
    range: TextRange,
    kind: PsiKind,
    raw: &'static str,
    name: Option<TextRange>,
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b >= 0x80
}

/// Build a lexical [`PsiFile`] for `text`.
pub fn build(language: &str, text: &str, version: u64, syntax: LexicalSyntax<'_>) -> PsiFile {
    let bytes = text.as_bytes();
    let n = bytes.len();
    let mut iv: Vec<Interval> = Vec::new();
    let mut open: Vec<(usize, u8)> = Vec::new();
    let mut i = 0;
    let push = |iv: &mut Vec<Interval>, s: usize, e: usize, kind, raw| {
        iv.push(Interval {
            range: TextRange::from_usize(s..e),
            kind,
            raw,
            name: None,
        })
    };
    while i < n {
        let rest = &text[i..];
        if let Some((o, c)) = syntax.block_comment
            && !o.is_empty()
            && rest.starts_with(o)
        {
            let end = rest[o.len()..]
                .find(c)
                .map_or(n, |p| i + o.len() + p + c.len());
            push(&mut iv, i, end, PsiKind::Comment, "comment");
            i = end;
            continue;
        }
        if let Some(lc) = syntax.line_comment
            && !lc.is_empty()
            && rest.starts_with(lc)
        {
            let end = rest.find('\n').map_or(n, |p| i + p);
            push(&mut iv, i, end, PsiKind::Comment, "comment");
            i = end;
            continue;
        }
        let b = bytes[i];
        match b {
            b'"' | b'\'' | b'`' => {
                // Closed on the same line, else not a string (lifetimes,
                // apostrophes in prose).
                let mut j = i + 1;
                let mut end = None;
                while j < n && bytes[j] != b'\n' {
                    if bytes[j] == b'\\' {
                        j += 2;
                        continue;
                    }
                    if bytes[j] == b {
                        end = Some(j + 1);
                        break;
                    }
                    j += 1;
                }
                match end {
                    Some(e) => {
                        push(&mut iv, i, e, PsiKind::StringLiteral, "string");
                        i = e;
                    }
                    None => i += 1,
                }
            }
            b'(' | b'[' | b'{' => {
                open.push((i, b));
                i += 1;
            }
            b')' | b']' | b'}' => {
                let want = match b {
                    b')' => b'(',
                    b']' => b'[',
                    _ => b'{',
                };
                if let Some(pos) = open.iter().rposition(|(_, c)| *c == want) {
                    let (o, _) = open[pos];
                    open.truncate(pos);
                    push(&mut iv, o, i + 1, PsiKind::Block, "brackets");
                }
                i += 1;
            }
            _ if is_word(b) => {
                let mut j = i;
                while j < n && is_word(bytes[j]) {
                    j += 1;
                }
                if !b.is_ascii_digit() {
                    push(&mut iv, i, j, PsiKind::Identifier, "word");
                }
                i = j;
            }
            _ => i += 1,
        }
    }
    declarations(text, &mut iv);

    // Outer first: by start, longer first, declarations before blocks.
    iv.sort_by_key(|x| {
        (
            x.range.start,
            std::cmp::Reverse(x.range.end),
            x.kind == PsiKind::Block,
        )
    });
    let mut b = PsiBuilder::new(language, text, version, "lexical");
    // End offsets of the open elements, parallel to the builder's stack.
    let mut ends: Vec<(u32, PsiKind)> = Vec::new();
    for x in iv {
        while ends.last().is_some_and(|(e, _)| *e <= x.range.start) {
            ends.pop();
            b.close();
        }
        if ends.last().is_some_and(|(e, _)| x.range.end > *e) {
            continue; // crosses its parent: not nested, dropped
        }
        let kind = if x.kind == PsiKind::Function && ends.iter().any(|(_, k)| k.is_type()) {
            PsiKind::Method
        } else {
            x.kind
        };
        let e = b.open(kind, x.raw, x.range);
        if let Some(name) = x.name {
            b.set_name(e, name);
        }
        ends.push((x.range.end, kind));
    }
    b.finish()
}

fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// Declarations from keyword lines; their range covers the indented body
/// (or a bracket block opened on the line).
fn declarations(text: &str, iv: &mut Vec<Interval>) {
    let lines: Vec<(usize, &str)> = {
        let mut v = Vec::new();
        let mut at = 0;
        for l in text.split_inclusive('\n') {
            v.push((at, l));
            at += l.len();
        }
        v
    };
    let mut found = Vec::new();
    for (li, &(start, line)) in lines.iter().enumerate() {
        let words: Vec<(usize, &str)> = word_spans(line).take(6).collect();
        let mut k = 0;
        while k < words.len() && MODIFIERS.contains(&words[k].1) {
            k += 1;
        }
        let Some(&(kw_at, kw)) = words.get(k) else {
            continue;
        };
        // Only when the keyword starts the code on the line.
        if line[..kw_at].split_whitespace().count() != k {
            continue;
        }
        let Some(kind) = keyword_kind(kw) else {
            continue;
        };
        let mut name = words.get(k + 1).copied();
        // Ruby `def self.name`.
        if let Some((at, "self")) = name
            && line[at + 4..].starts_with('.')
        {
            name = words.get(k + 2).copied();
        }
        let Some((name_at, name)) = name else {
            continue;
        };
        let decl_start = start + words[0].0;
        let mut end = start + line.trim_end().len();
        // A bracket block opened on this line and closed later.
        if let Some(block) = iv.iter().find(|x| {
            x.kind == PsiKind::Block
                && (x.range.start as usize) >= start
                && (x.range.start as usize) < start + line.len()
                && (x.range.end as usize) > end
        }) {
            end = block.range.end as usize;
        } else {
            // An indented body, plus an `end` at the same indent.
            let ind = indent_of(line);
            let mut j = li + 1;
            while j < lines.len() {
                let l = lines[j].1;
                if l.trim().is_empty() {
                    j += 1;
                    continue;
                }
                if indent_of(l) > ind {
                    end = lines[j].0 + l.trim_end().len();
                    j += 1;
                    continue;
                }
                let t = l.trim_start();
                if indent_of(l) == ind && (t.starts_with("end") || t.starts_with('}')) {
                    end = lines[j].0 + l.trim_end().len();
                }
                break;
            }
        }
        found.push(Interval {
            range: TextRange::from_usize(decl_start..end),
            kind,
            raw: "declaration",
            name: Some(TextRange::from_usize(
                start + name_at..start + name_at + name.len(),
            )),
        });
    }
    iv.extend(found);
}

fn word_spans(line: &str) -> impl Iterator<Item = (usize, &str)> {
    let b = line.as_bytes();
    let mut i = 0;
    std::iter::from_fn(move || {
        while i < b.len() && !is_word(b[i]) {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        let s = i;
        while i < b.len() && is_word(b[i]) {
            i += 1;
        }
        Some((s, &line[s..i]))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::select::extend_selection;

    const RUBY: LexicalSyntax<'static> = LexicalSyntax {
        line_comment: Some("#"),
        block_comment: None,
    };

    #[test]
    fn ruby_outline_and_blocks() {
        let src =
            "# maze\nclass Maze\n  def solve(x)\n    walk(x, \"a)\")\n  end\nend\ndef main\nend\n";
        let f = build("Ruby", src, 1, RUBY);
        let syms: Vec<(String, PsiKind, usize)> = f
            .symbols()
            .into_iter()
            .map(|s| (s.name, s.kind, s.depth))
            .collect();
        assert_eq!(
            syms,
            [
                ("Maze".into(), PsiKind::Class, 0),
                ("solve".into(), PsiKind::Method, 1),
                ("main".into(), PsiKind::Function, 0)
            ]
        );
        let class = f.symbols()[0].element;
        assert!(f.text_of(class).ends_with("end\nend"));
        // The ")" in the string does not close the call's brackets.
        let x = f.element_at(src.find("x, ").unwrap() as u32);
        assert_eq!(f.kind(x), PsiKind::Identifier);
        let block = f.parent(x).unwrap();
        assert_eq!(f.text_of(block), "(x, \"a)\")");
        assert_eq!(f.kind(f.first_child(f.root()).unwrap()), PsiKind::Comment);
        assert!(!f.has_errors());
    }

    #[test]
    fn selection_grows_through_brackets() {
        let src = "local t = { a = f(1, b) }\n";
        let f = build("Lua", src, 0, RUBY);
        let at = src.find('b').unwrap() as u32;
        let mut sel = TextRange::empty(at);
        let mut seen = Vec::new();
        while let Some(next) = extend_selection(&f, sel) {
            seen.push(f.slice(next).to_owned());
            sel = next;
        }
        assert_eq!(seen[0], "b");
        assert_eq!(seen[1], "1, b");
        assert_eq!(seen[2], "(1, b)");
        assert_eq!(seen.last().unwrap(), src);
    }

    #[test]
    fn unbalanced_input_never_panics() {
        for src in ["}{)(", "\"unterminated", "/* open", "def", "", "é(ü"] {
            let f = build(
                "X",
                src,
                0,
                LexicalSyntax {
                    line_comment: Some("//"),
                    block_comment: Some(("/*", "*/")),
                },
            );
            assert_eq!(f.range(f.root()).len() as usize, src.len());
        }
    }
}
