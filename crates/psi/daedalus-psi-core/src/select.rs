//! Structural selection on PSI: extend to the next enclosing element (and
//! the inside of a bracketed one), then the line, then the file; shrink
//! walks the steps back. Byte ranges. (The editor's Ctrl+W keeps using
//! `daedalus_lang::expand`, which `daedalus-psi-parser` exposes on a
//! document; this works on any `PsiFile`, lexical ones included.)

use crate::file::PsiFile;
use crate::range::TextRange;

const PAIRS: [(u8, u8); 4] = [(b'(', b')'), (b'[', b']'), (b'{', b'}'), (b'<', b'>')];

/// The next larger selection around `sel`, or `None` at the whole file.
pub fn extend_selection(file: &PsiFile, sel: TextRange) -> Option<TextRange> {
    let text = file.text().as_bytes();
    let len = text.len() as u32;
    let sel = TextRange::new(sel.start.min(len), sel.end.min(len));
    let mut candidates = Vec::new();
    let start = file.covering_element(sel);
    for e in file.ancestors_and_self(start) {
        let r = file.range(e);
        candidates.push(r);
        if let Some(inner) = inside(text, r) {
            candidates.push(inner);
        }
    }
    // The selection's lines: trimmed, then whole.
    let first = file.line_of(sel.start);
    let last = file.line_of(if sel.end > sel.start {
        sel.end - 1
    } else {
        sel.end
    });
    let whole = TextRange::new(file.line_start(first), file.line_start(last + 1).min(len));
    candidates.push(trim(text, whole));
    candidates.push(whole);
    candidates.push(TextRange::new(0, len));
    candidates
        .into_iter()
        .filter(|c| c.contains_range(sel) && c.len() > sel.len())
        .min_by_key(|c| (c.len(), std::cmp::Reverse(c.start)))
}

fn trim(text: &[u8], r: TextRange) -> TextRange {
    let (mut s, mut e) = (r.start, r.end);
    while s < e && text[s as usize].is_ascii_whitespace() {
        s += 1;
    }
    while e > s && text[e as usize - 1].is_ascii_whitespace() {
        e -= 1;
    }
    TextRange::new(s, e)
}

/// The inside of a range that starts and ends with a bracket pair.
fn inside(text: &[u8], r: TextRange) -> Option<TextRange> {
    if r.len() < 2 {
        return None;
    }
    let (a, b) = (text[r.start as usize], text[r.end as usize - 1]);
    if !PAIRS.contains(&(a, b)) && !(a == b && matches!(a, b'"' | b'\'' | b'`')) {
        return None;
    }
    let t = trim(text, TextRange::new(r.start + 1, r.end - 1));
    (!t.is_empty()).then_some(t)
}

/// Extend / shrink with memory: shrinking returns to the selections that
/// extending came from (as long as the user did not move in between).
#[derive(Clone, Debug, Default)]
pub struct SelectionStack {
    history: Vec<TextRange>,
}

impl SelectionStack {
    pub fn extend(&mut self, file: &PsiFile, current: TextRange) -> Option<TextRange> {
        let next = extend_selection(file, current)?;
        self.history.push(current);
        Some(next)
    }

    /// The selection before the last extend that is inside `current`.
    pub fn shrink(&mut self, current: TextRange) -> Option<TextRange> {
        while let Some(prev) = self.history.pop() {
            if current.contains_range(prev) && prev != current {
                return Some(prev);
            }
        }
        None
    }

    pub fn clear(&mut self) {
        self.history.clear();
    }
}
