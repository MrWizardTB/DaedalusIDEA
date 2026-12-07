//! Extend Selection (Ctrl+W): the smallest syntactic unit that strictly
//! contains the selection: the word, then each enclosing tree-sitter node
//! (and the inside of a bracketed or quoted node), then the line, then the
//! whole file. Without a parse tree the steps are lexical: word, inside of
//! the enclosing brackets, the brackets, line, file.
//!
//! Shrink Selection (Ctrl+Shift+W) walks back the steps taken; the stack of
//! earlier selections lives with the editor tab (see `daedalus-core`).
//!
//! All ranges are char ranges of the rope; nothing is parsed here.

use std::ops::Range;

use ropey::Rope;
use tree_sitter::{Node, Tree};

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Opening delimiters whose node's inside is a selection step.
const OPEN: &[&str] = &["(", "[", "{", "<", "\"", "'", "`", "\"\"\"", "'''", "r\""];
const CLOSE: &[&str] = &[")", "]", "}", ">", "\"", "'", "`", "\"\"\"", "'''"];

/// The next larger selection around `sel`, or `None` when it already is the
/// whole file.
pub fn extend(rope: &Rope, tree: Option<&Tree>, sel: Range<usize>) -> Option<Range<usize>> {
    let len = rope.len_chars();
    let sel = sel.start.min(len)..sel.end.min(len);
    let mut candidates: Vec<Range<usize>> = Vec::new();
    candidates.extend(word(rope, &sel));
    match tree {
        Some(tree) => nodes(rope, tree, &sel, &mut candidates),
        None => brackets(rope, &sel, &mut candidates),
    }
    lines(rope, &sel, &mut candidates);
    candidates.push(0..len);
    candidates
        .into_iter()
        .filter(|c| c.start <= sel.start && c.end >= sel.end && c.len() > sel.len())
        .min_by_key(|c| (c.len(), std::cmp::Reverse(c.start)))
}

/// The word touching the selection (it must lie within one word).
fn word(rope: &Rope, sel: &Range<usize>) -> Option<Range<usize>> {
    let len = rope.len_chars();
    let mut start = sel.start;
    while start > 0 && is_word(rope.char(start - 1)) {
        start -= 1;
    }
    let mut end = sel.end;
    while end < len && is_word(rope.char(end)) {
        end += 1;
    }
    let inside = (start..end).all(|i| is_word(rope.char(i)));
    (end > start && inside).then_some(start..end)
}

/// Each node around the selection and, for delimited nodes, their inside.
fn nodes(rope: &Rope, tree: &Tree, sel: &Range<usize>, out: &mut Vec<Range<usize>>) {
    let byte = |c: usize| rope.char_to_byte(c);
    let char_of = |b: usize| rope.byte_to_char(b.min(rope.len_bytes()));
    let (bs, be) = (byte(sel.start), byte(sel.end));
    let mut node: Option<Node> = tree.root_node().descendant_for_byte_range(bs, be);
    while let Some(n) = node {
        let r = char_of(n.start_byte())..char_of(n.end_byte());
        out.push(r);
        if let Some(inner) = inside(rope, n) {
            out.push(inner);
        }
        node = n.parent();
    }
}

/// The inside of a node that starts and ends with matching delimiters, with
/// the whitespace next to them left out.
fn inside(rope: &Rope, n: Node) -> Option<Range<usize>> {
    let count = n.child_count();
    if count < 2 {
        return None;
    }
    let (first, last) = (n.child(0)?, n.child(count - 1)?);
    if !OPEN.contains(&first.kind()) || !CLOSE.contains(&last.kind()) {
        return None;
    }
    let char_of = |b: usize| rope.byte_to_char(b.min(rope.len_bytes()));
    let (mut s, mut e) = (char_of(first.end_byte()), char_of(last.start_byte()));
    while s < e && rope.char(s).is_whitespace() {
        s += 1;
    }
    while e > s && rope.char(e - 1).is_whitespace() {
        e -= 1;
    }
    (e > s).then_some(s..e)
}

/// Without a tree: the brackets enclosing the selection, inside and whole.
/// Quotes are not tracked, so a bracket inside a string can mislead it.
fn brackets(rope: &Rope, sel: &Range<usize>, out: &mut Vec<Range<usize>>) {
    let pairs = [('(', ')'), ('[', ']'), ('{', '}')];
    let len = rope.len_chars();
    let mut start = sel.start;
    // Each level outwards, up to a sane depth.
    for _ in 0..64 {
        let mut depth = [0usize; 3];
        let mut open = None;
        let mut i = start;
        while i > 0 {
            i -= 1;
            let c = rope.char(i);
            if let Some(k) = pairs.iter().position(|p| p.1 == c) {
                depth[k] += 1;
            } else if let Some(k) = pairs.iter().position(|p| p.0 == c) {
                if depth[k] == 0 {
                    open = Some((i, k));
                    break;
                }
                depth[k] -= 1;
            }
        }
        let Some((o, k)) = open else { return };
        let (oc, cc) = pairs[k];
        let mut d = 0usize;
        let mut close = None;
        for j in o + 1..len {
            let c = rope.char(j);
            if c == oc {
                d += 1;
            } else if c == cc {
                if d == 0 {
                    close = Some(j);
                    break;
                }
                d -= 1;
            }
        }
        let Some(c) = close else { return };
        if c < sel.end {
            start = o;
            continue;
        }
        let (mut s, mut e) = (o + 1, c);
        while s < e && rope.char(s).is_whitespace() {
            s += 1;
        }
        while e > s && rope.char(e - 1).is_whitespace() {
            e -= 1;
        }
        if e > s {
            out.push(s..e);
        }
        out.push(o..c + 1);
        start = o;
    }
}

/// The text of the selection's lines without their indentation, then the
/// whole lines with their line breaks.
fn lines(rope: &Rope, sel: &Range<usize>, out: &mut Vec<Range<usize>>) {
    let first = rope.char_to_line(sel.start);
    let last_char = if sel.end > sel.start {
        sel.end - 1
    } else {
        sel.end
    };
    let last = rope.char_to_line(last_char.min(rope.len_chars()));
    let start = rope.line_to_char(first);
    let end = if last + 1 < rope.len_lines() {
        rope.line_to_char(last + 1)
    } else {
        rope.len_chars()
    };
    let (mut s, mut e) = (start, end);
    while s < e && rope.char(s).is_whitespace() {
        s += 1;
    }
    while e > s && rope.char(e - 1).is_whitespace() {
        e -= 1;
    }
    if e > s {
        out.push(s..e);
    }
    out.push(start..end);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(src: &str, needle: &str) -> usize {
        src.find(needle)
            .map(|b| Rope::from_str(src).byte_to_char(b))
            .unwrap()
    }

    /// Every step from a cursor on `from`, as text.
    fn steps(src: &str, tree: Option<&Tree>, from: &str) -> Vec<String> {
        let rope = Rope::from_str(src);
        let c = at(src, from);
        let mut sel = c..c;
        let mut out = Vec::new();
        while let Some(next) = extend(&rope, tree, sel.clone()) {
            assert!(next.start <= sel.start && next.end >= sel.end && next.len() > sel.len());
            out.push(rope.slice(next.clone()).to_string());
            sel = next;
        }
        out
    }

    #[test]
    fn lexical_steps_without_a_tree() {
        let src = "fn main() {\n    let x = foo(1, bar);\n}\n";
        let s = steps(src, None, "bar");
        assert_eq!(s[0], "bar");
        assert_eq!(s[1], "1, bar");
        assert_eq!(s[2], "(1, bar)");
        assert_eq!(s[3], "let x = foo(1, bar);");
        assert!(s.contains(&"{\n    let x = foo(1, bar);\n}".to_owned()));
        assert_eq!(s.last().unwrap(), src);
    }

    #[test]
    fn whole_file_is_the_end() {
        let rope = Rope::from_str("abc");
        assert_eq!(extend(&rope, None, 0..3), None);
        assert_eq!(extend(&rope, None, 1..1), Some(0..3));
        let empty = Rope::from_str("");
        assert_eq!(extend(&empty, None, 0..0), None);
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-rust"),
        ignore = "needs grammars not in this edition: rust"
    )]
    fn syntax_steps_follow_the_tree() {
        use crate::buffer::TextBuffer;
        use crate::language::Language;
        use crate::syntax::Syntax;
        let src = "fn main() {\n    let total = add(1, 2) * 3;\n}\n";
        let mut buf = TextBuffer::from_text(src);
        let syn = Syntax::new(Language::Rust, &mut buf).unwrap();
        let s = steps(src, syn.tree(), "add");
        assert_eq!(s[0], "add");
        assert_eq!(s[1], "add(1, 2)");
        assert_eq!(s[2], "add(1, 2) * 3");
        assert_eq!(s[3], "let total = add(1, 2) * 3;");
        assert!(s.contains(&"{\n    let total = add(1, 2) * 3;\n}".to_owned()));
        assert_eq!(s.last().unwrap(), src);
        // The inside of the argument list comes before the list itself.
        let s = steps(src, syn.tree(), "2)");
        assert_eq!(&s[..3], ["2", "1, 2", "(1, 2)"]);
    }

    #[test]
    fn multibyte_text() {
        let src = "let s = «ünïcode» + x;";
        let s = steps(src, None, "nïc");
        assert_eq!(s[0], "ünïcode");
    }
}
