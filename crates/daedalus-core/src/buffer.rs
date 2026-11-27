//! Editor text buffer backed by a [`ropey::Rope`].
//!
//! Text is never stored as a `Vec<String>` of lines: every query goes through the
//! rope, and callers get [`RopeSlice`]s back. Positions are char indices into the
//! rope unless a method says otherwise.

use std::io;
use std::ops::Range;

use ropey::{Rope, RopeSlice};

/// Line ending style detected in (and written back to) a buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineEnding {
    #[default]
    Lf,
    CrLf,
}

impl LineEnding {
    pub fn label(self) -> &'static str {
        match self {
            Self::Lf => "LF",
            Self::CrLf => "CRLF",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
        }
    }
}

/// Zero-based line / column (column counted in chars).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct LineCol {
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug)]
pub struct TextBuffer {
    rope: Rope,
    /// Caret position (char index).
    cursor: usize,
    /// Selection anchor; the selection is `anchor..cursor` (in either order).
    anchor: Option<usize>,
    /// Column the caret wants to be in when moving vertically.
    preferred_col: Option<usize>,
    line_ending: LineEnding,
    /// Bumped on every edit, so caches (highlighting, LSP sync) can invalidate.
    version: u64,
    saved_version: u64,
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::from_text("")
    }
}

impl TextBuffer {
    pub fn from_text(text: &str) -> Self {
        let line_ending = if text.contains("\r\n") {
            LineEnding::CrLf
        } else {
            LineEnding::Lf
        };
        Self {
            rope: Rope::from_str(text),
            cursor: 0,
            anchor: None,
            preferred_col: None,
            line_ending,
            version: 0,
            saved_version: 0,
        }
    }

    pub fn from_reader(reader: impl io::Read) -> io::Result<Self> {
        let rope = Rope::from_reader(reader)?;
        let line_ending = detect_line_ending(&rope);
        Ok(Self {
            rope,
            cursor: 0,
            anchor: None,
            preferred_col: None,
            line_ending,
            version: 0,
            saved_version: 0,
        })
    }

    pub fn write_to(&self, writer: impl io::Write) -> io::Result<()> {
        self.rope.write_to(writer)
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    /// Number of lines, counting a trailing empty line after a final newline.
    pub fn len_lines(&self) -> usize {
        self.rope.len_lines()
    }

    /// Line `idx` including its line break, if any.
    pub fn line(&self, idx: usize) -> RopeSlice<'_> {
        self.rope.line(idx)
    }

    /// Line `idx` without its trailing `\n` / `\r\n`.
    pub fn line_content(&self, idx: usize) -> RopeSlice<'_> {
        let line = self.rope.line(idx);
        let mut end = line.len_chars();
        if end > 0 && line.char(end - 1) == '\n' {
            end -= 1;
            if end > 0 && line.char(end - 1) == '\r' {
                end -= 1;
            }
        }
        line.slice(..end)
    }

    pub fn line_len(&self, idx: usize) -> usize {
        self.line_content(idx).len_chars()
    }

    pub fn line_ending(&self) -> LineEnding {
        self.line_ending
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn is_dirty(&self) -> bool {
        self.version != self.saved_version
    }

    pub fn mark_saved(&mut self) {
        self.saved_version = self.version;
    }

    // ---- positions ---------------------------------------------------------

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn cursor_line_col(&self) -> LineCol {
        self.line_col(self.cursor)
    }

    pub fn line_col(&self, char_idx: usize) -> LineCol {
        let char_idx = char_idx.min(self.len_chars());
        let line = self.rope.char_to_line(char_idx);
        LineCol {
            line,
            col: char_idx - self.rope.line_to_char(line),
        }
    }

    /// Char index of `pos`, clamping line and column into range.
    pub fn char_idx(&self, pos: LineCol) -> usize {
        let line = pos.line.min(self.len_lines().saturating_sub(1));
        self.rope.line_to_char(line) + pos.col.min(self.line_len(line))
    }

    pub fn selection(&self) -> Option<Range<usize>> {
        let anchor = self.anchor?;
        (anchor != self.cursor).then(|| anchor.min(self.cursor)..anchor.max(self.cursor))
    }

    pub fn selected_text(&self) -> Option<String> {
        self.selection().map(|r| self.rope.slice(r).to_string())
    }

    /// Place the caret. With `extend`, the selection grows from the current anchor.
    pub fn set_cursor(&mut self, char_idx: usize, extend: bool) {
        let char_idx = char_idx.min(self.len_chars());
        if extend {
            self.anchor.get_or_insert(self.cursor);
        } else {
            self.anchor = None;
        }
        self.cursor = char_idx;
        self.preferred_col = None;
    }

    pub fn select_all(&mut self) {
        self.anchor = Some(0);
        self.cursor = self.len_chars();
    }

    // ---- caret movement ----------------------------------------------------

    pub fn move_left(&mut self, extend: bool) {
        if !extend && let Some(sel) = self.selection() {
            return self.set_cursor(sel.start, false);
        }
        self.set_cursor(self.cursor.saturating_sub(1), extend);
    }

    pub fn move_right(&mut self, extend: bool) {
        if !extend && let Some(sel) = self.selection() {
            return self.set_cursor(sel.end, false);
        }
        self.set_cursor(self.cursor + 1, extend);
    }

    pub fn move_vertical(&mut self, delta: isize, extend: bool) {
        let pos = self.cursor_line_col();
        let want_col = self.preferred_col.unwrap_or(pos.col);
        let last = self.len_lines().saturating_sub(1) as isize;
        let line = (pos.line as isize + delta).clamp(0, last) as usize;
        let target = self.char_idx(LineCol {
            line,
            col: want_col,
        });
        self.set_cursor(target, extend);
        self.preferred_col = Some(want_col);
    }

    pub fn move_line_start(&mut self, extend: bool) {
        let line = self.cursor_line_col().line;
        // Smart home: first non-blank, then column 0.
        let content = self.line_content(line);
        let indent = content.chars().take_while(|c| c.is_whitespace()).count();
        let col = if self.cursor_line_col().col == indent {
            0
        } else {
            indent
        };
        self.set_cursor(self.char_idx(LineCol { line, col }), extend);
    }

    pub fn move_line_end(&mut self, extend: bool) {
        let line = self.cursor_line_col().line;
        self.set_cursor(
            self.char_idx(LineCol {
                line,
                col: usize::MAX,
            }),
            extend,
        );
    }

    pub fn move_word(&mut self, forward: bool, extend: bool) {
        let len = self.len_chars();
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let mut i = self.cursor;
        if forward {
            while i < len && !is_word(self.rope.char(i)) {
                i += 1;
            }
            while i < len && is_word(self.rope.char(i)) {
                i += 1;
            }
        } else {
            while i > 0 && !is_word(self.rope.char(i - 1)) {
                i -= 1;
            }
            while i > 0 && is_word(self.rope.char(i - 1)) {
                i -= 1;
            }
        }
        self.set_cursor(i, extend);
    }

    // ---- editing -----------------------------------------------------------

    pub fn insert(&mut self, char_idx: usize, text: &str) {
        let char_idx = char_idx.min(self.len_chars());
        self.rope.insert(char_idx, text);
        self.version += 1;
    }

    pub fn remove(&mut self, range: Range<usize>) {
        let end = range.end.min(self.len_chars());
        let start = range.start.min(end);
        if start == end {
            return;
        }
        self.rope.remove(start..end);
        self.version += 1;
    }

    /// Replace the selection (if any) with `text` and move the caret after it.
    pub fn insert_at_cursor(&mut self, text: &str) {
        let at = self.delete_selection().unwrap_or(self.cursor);
        self.insert(at, text);
        self.set_cursor(at + text.chars().count(), false);
    }

    /// Insert a newline, carrying over the current line's indentation.
    pub fn insert_newline(&mut self) {
        let line = self.cursor_line_col().line;
        let indent: String = self
            .line_content(line)
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        let text = format!("{}{indent}", self.line_ending.as_str());
        self.insert_at_cursor(&text);
    }

    pub fn backspace(&mut self) {
        if self.delete_selection().is_some() || self.cursor == 0 {
            return;
        }
        let start = self.cursor - 1;
        // Treat "\r\n" as one unit.
        let start =
            if start > 0 && self.rope.char(start) == '\n' && self.rope.char(start - 1) == '\r' {
                start - 1
            } else {
                start
            };
        self.remove(start..self.cursor);
        self.set_cursor(start, false);
    }

    pub fn delete_forward(&mut self) {
        if self.delete_selection().is_some() || self.cursor >= self.len_chars() {
            return;
        }
        let end = if self.rope.char(self.cursor) == '\r'
            && self.cursor + 1 < self.len_chars()
            && self.rope.char(self.cursor + 1) == '\n'
        {
            self.cursor + 2
        } else {
            self.cursor + 1
        };
        self.remove(self.cursor..end);
    }

    /// Delete the selection, returning where it started.
    pub fn delete_selection(&mut self) -> Option<usize> {
        let sel = self.selection()?;
        self.remove(sel.clone());
        self.set_cursor(sel.start, false);
        Some(sel.start)
    }
}

fn detect_line_ending(rope: &Rope) -> LineEnding {
    // Look at the first line break only; mixed files are reported as the first style.
    for line in rope.lines().take(1) {
        let n = line.len_chars();
        if n >= 2 && line.char(n - 1) == '\n' && line.char(n - 2) == '\r' {
            return LineEnding::CrLf;
        }
    }
    LineEnding::Lf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines_and_reads_content() {
        let b = TextBuffer::from_text("fn main() {\n    println!();\n}\n");
        assert_eq!(b.len_lines(), 4);
        assert_eq!(b.line_content(1).to_string(), "    println!();");
        assert_eq!(b.line_len(2), 1);
        assert_eq!(b.line_len(3), 0);
    }

    #[test]
    fn crlf_is_detected_and_stripped() {
        let b = TextBuffer::from_reader("a\r\nb\r\n".as_bytes()).unwrap();
        assert_eq!(b.line_ending(), LineEnding::CrLf);
        assert_eq!(b.line_content(0).to_string(), "a");
        let b = TextBuffer::from_text("a\nb");
        assert_eq!(b.line_ending(), LineEnding::Lf);
    }

    #[test]
    fn line_col_round_trip() {
        let b = TextBuffer::from_text("abc\nde\n\nfghij");
        for idx in 0..=b.len_chars() {
            assert_eq!(b.char_idx(b.line_col(idx)), idx);
        }
        assert_eq!(b.line_col(5), LineCol { line: 1, col: 1 });
        // Clamping.
        assert_eq!(b.char_idx(LineCol { line: 1, col: 99 }), 6);
        assert_eq!(b.char_idx(LineCol { line: 99, col: 0 }), 8);
    }

    #[test]
    fn typing_and_deleting() {
        let mut b = TextBuffer::default();
        b.insert_at_cursor("helo");
        b.move_left(false);
        b.insert_at_cursor("l");
        assert_eq!(b.rope().to_string(), "hello");
        assert!(b.is_dirty());
        b.backspace();
        b.backspace();
        assert_eq!(b.rope().to_string(), "heo");
        b.delete_forward();
        assert_eq!(b.rope().to_string(), "he");
        b.mark_saved();
        assert!(!b.is_dirty());
    }

    #[test]
    fn newline_keeps_indent() {
        let mut b = TextBuffer::from_text("    let x = 1;");
        b.move_line_end(false);
        b.insert_newline();
        b.insert_at_cursor("y");
        assert_eq!(b.rope().to_string(), "    let x = 1;\n    y");
        assert_eq!(b.cursor_line_col(), LineCol { line: 1, col: 5 });
    }

    #[test]
    fn crlf_backspace_removes_both_chars() {
        let mut b = TextBuffer::from_text("a\r\nb");
        b.set_cursor(3, false);
        b.backspace();
        assert_eq!(b.rope().to_string(), "ab");
    }

    #[test]
    fn selection_replace_and_select_all() {
        let mut b = TextBuffer::from_text("hello world");
        b.set_cursor(6, false);
        b.move_word(true, true);
        assert_eq!(b.selected_text().as_deref(), Some("world"));
        b.insert_at_cursor("rope");
        assert_eq!(b.rope().to_string(), "hello rope");
        b.select_all();
        b.backspace();
        assert_eq!(b.len_chars(), 0);
    }

    #[test]
    fn vertical_movement_keeps_preferred_column() {
        let mut b = TextBuffer::from_text("long line here\nab\nanother long line");
        b.set_cursor(10, false);
        b.move_vertical(1, false);
        assert_eq!(b.cursor_line_col(), LineCol { line: 1, col: 2 });
        b.move_vertical(1, false);
        assert_eq!(b.cursor_line_col(), LineCol { line: 2, col: 10 });
        b.move_vertical(-10, false);
        assert_eq!(b.cursor_line_col().line, 0);
    }

    #[test]
    fn smart_home() {
        let mut b = TextBuffer::from_text("    code");
        b.move_line_end(false);
        b.move_line_start(false);
        assert_eq!(b.cursor(), 4);
        b.move_line_start(false);
        assert_eq!(b.cursor(), 0);
    }

    #[test]
    fn large_buffer_line_access() {
        let text: String = (0..10_000).map(|i| format!("let x{i} = {i};\n")).collect();
        let b = TextBuffer::from_text(&text);
        assert_eq!(b.len_lines(), 10_001);
        assert_eq!(b.line_content(9_999).to_string(), "let x9999 = 9999;");
    }
}
