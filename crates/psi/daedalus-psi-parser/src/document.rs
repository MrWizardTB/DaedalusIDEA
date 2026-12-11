//! [`PsiDocument`]: text + incremental tree-sitter parse + lazily built PSI.

use std::ops::Range;
use std::sync::Arc;

use daedalus_lang::Language;
use daedalus_lang::buffer::ByteEdit;
use daedalus_psi_core::lexical::{self, LexicalSyntax};
use daedalus_psi_core::{PsiFile, TextRange};
use ropey::Rope;
use tree_sitter::{InputEdit, Parser, Point, Tree};

use crate::convert::psi_from_tree;

/// One file being edited: its text (a rope), the tree-sitter parse kept
/// across edits (old-tree reuse) and the PSI, rebuilt on demand after an
/// edit. Languages without a grammar in this build get a lexical PSI.
pub struct PsiDocument {
    language: Language,
    rope: Rope,
    parser: Option<Parser>,
    tree: Option<Tree>,
    version: u64,
    psi: Option<Arc<PsiFile>>,
}

impl std::fmt::Debug for PsiDocument {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PsiDocument")
            .field("language", &self.language)
            .field("version", &self.version)
            .field("bytes", &self.rope.len_bytes())
            .field("parsed", &self.tree.is_some())
            .finish()
    }
}

/// A parser for `language` in this build and edition (same gate as
/// highlighting), or `None`.
fn parser_for(language: Language) -> Option<Parser> {
    let grammar = daedalus_lang::syntax::ts_language(language)?;
    let mut p = Parser::new();
    p.set_language(&grammar).ok()?;
    Some(p)
}

fn parse_rope(parser: &mut Parser, rope: &Rope, old: Option<&Tree>) -> Option<Tree> {
    let len = rope.len_bytes();
    let mut read = |byte: usize, _: Point| -> &[u8] {
        if byte >= len {
            return &[];
        }
        let (chunk, chunk_start, _, _) = rope.chunk_at_byte(byte);
        &chunk.as_bytes()[byte - chunk_start..]
    };
    parser.parse_with_options(&mut read, old, None)
}

fn point_at(rope: &Rope, byte: usize) -> Point {
    let row = rope.byte_to_line(byte);
    Point::new(row, byte - rope.line_to_byte(row))
}

/// Whether `lang` has a grammar here (else PSI is lexical).
pub fn has_grammar(language: Language) -> bool {
    daedalus_lang::syntax::ts_language(language).is_some()
}

impl PsiDocument {
    pub fn new(language: Language, text: &str) -> Self {
        let rope = Rope::from_str(text);
        let mut parser = parser_for(language);
        let tree = parser.as_mut().and_then(|p| parse_rope(p, &rope, None));
        Self {
            language,
            rope,
            parser,
            tree,
            version: 0,
            psi: None,
        }
    }

    pub fn language(&self) -> Language {
        self.language
    }

    /// Bumped on every edit; the PSI's [`PsiFile::version`].
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn rope(&self) -> &Rope {
        &self.rope
    }

    pub fn text(&self) -> String {
        self.rope.to_string()
    }

    /// The tree-sitter parse (`None` without a grammar). For code that
    /// needs raw nodes (injections, queries); prefer the PSI.
    pub fn tree(&self) -> Option<&Tree> {
        self.tree.as_ref()
    }

    /// Whether the PSI comes from a grammar (else it is lexical).
    pub fn is_parsed(&self) -> bool {
        self.tree.is_some()
    }

    /// The PSI of the current text, built on first use after an edit.
    pub fn psi(&mut self) -> Arc<PsiFile> {
        if let Some(p) = &self.psi {
            return p.clone();
        }
        let text = self.rope.to_string();
        let file = match &self.tree {
            Some(tree) => psi_from_tree(self.language, &text, tree, self.version),
            None => lexical_psi(self.language, &text, self.version),
        };
        let file = Arc::new(file);
        self.psi = Some(file.clone());
        file
    }

    /// Replace the bytes in `range` with `new_text` and re-parse
    /// incrementally. Returns the ranges (in the new text) whose syntax
    /// may have changed, the edited range included. Out-of-bounds ranges
    /// are clamped; a range that splits a char is widened to whole chars.
    pub fn edit(&mut self, range: Range<usize>, new_text: &str) -> Vec<TextRange> {
        let len = self.rope.len_bytes();
        let end = range.end.min(len);
        let start = range.start.min(end);
        // Whole chars only.
        let (cs, ce) = (self.rope.byte_to_char(start), self.rope.byte_to_char(end));
        let ce = if self.rope.char_to_byte(ce) < end {
            ce + 1
        } else {
            ce
        };
        let (start, end) = (self.rope.char_to_byte(cs), self.rope.char_to_byte(ce));
        let start_position = point_at(&self.rope, start);
        let old_end_position = point_at(&self.rope, end);
        self.rope.remove(cs..ce);
        self.rope.insert(cs, new_text);
        let new_end = start + new_text.len();
        let edit = InputEdit {
            start_byte: start,
            old_end_byte: end,
            new_end_byte: new_end,
            start_position,
            old_end_position,
            new_end_position: point_at(&self.rope, new_end),
        };
        self.after_edits(&[edit], TextRange::from_usize(start..new_end))
    }

    /// Follow an editor buffer: `rope` is its text after `edits` (from
    /// `TextBuffer::take_edits`, or recorded alongside a `Syntax` update).
    pub fn sync(&mut self, rope: &Rope, edits: &[ByteEdit]) -> Vec<TextRange> {
        self.rope = rope.clone();
        if edits.is_empty() {
            return Vec::new();
        }
        let mut touched = TextRange::from_usize(edits[0].start_byte..edits[0].new_end_byte);
        let input: Vec<InputEdit> = edits
            .iter()
            .map(|e| {
                touched = touched.cover(TextRange::from_usize(e.start_byte..e.new_end_byte));
                InputEdit {
                    start_byte: e.start_byte,
                    old_end_byte: e.old_end_byte,
                    new_end_byte: e.new_end_byte,
                    start_position: Point::new(e.start.row, e.start.column),
                    old_end_position: Point::new(e.old_end.row, e.old_end.column),
                    new_end_position: Point::new(e.new_end.row, e.new_end.column),
                }
            })
            .collect();
        self.after_edits(&input, touched)
    }

    /// Replace the whole text (full re-parse).
    pub fn set_text(&mut self, text: &str) {
        self.rope = Rope::from_str(text);
        self.tree = None;
        if let Some(p) = self.parser.as_mut() {
            self.tree = parse_rope(p, &self.rope, None);
        }
        self.version += 1;
        self.psi = None;
    }

    fn after_edits(&mut self, edits: &[InputEdit], touched: TextRange) -> Vec<TextRange> {
        self.version += 1;
        self.psi = None;
        let mut changed = vec![touched];
        let (Some(parser), Some(mut old)) = (self.parser.as_mut(), self.tree.take()) else {
            return changed;
        };
        for e in edits {
            old.edit(e);
        }
        let new = parse_rope(parser, &self.rope, Some(&old));
        if let Some(new) = &new {
            changed.extend(
                old.changed_ranges(new)
                    .map(|r| TextRange::from_usize(r.start_byte..r.end_byte)),
            );
        }
        self.tree = new;
        changed
    }

    /// Ctrl+W on this document: the next larger selection around the
    /// **char** range `sel`, exactly as the editor computes it
    /// (`daedalus_lang::expand::extend`: word, each enclosing node and its
    /// bracketed inside, line, file).
    pub fn extend_selection(&self, sel: Range<usize>) -> Option<Range<usize>> {
        daedalus_lang::expand::extend(&self.rope, self.tree.as_ref(), sel)
    }

    /// Byte offset of char index `c` (PSI ranges are bytes).
    pub fn char_to_byte(&self, c: usize) -> u32 {
        let c = c.min(self.rope.len_chars());
        u32::try_from(self.rope.char_to_byte(c)).unwrap_or(u32::MAX)
    }

    /// Char index of byte offset `b`.
    pub fn byte_to_char(&self, b: u32) -> usize {
        self.rope
            .byte_to_char((b as usize).min(self.rope.len_bytes()))
    }
}

/// The lexical PSI for `language` (comments from its syntax table).
pub fn lexical_psi(language: Language, text: &str, version: u64) -> PsiFile {
    lexical::build(
        language.display_name(),
        text,
        version,
        LexicalSyntax {
            line_comment: language.line_comment(),
            block_comment: language.block_comment(),
        },
    )
}

/// One-shot: the PSI of `text` (tree-sitter when the grammar is in this
/// build, lexical otherwise).
pub fn parse(language: Language, text: &str) -> PsiFile {
    match parser_for(language)
        .as_mut()
        .and_then(|p| p.parse(text, None))
    {
        Some(tree) => psi_from_tree(language, text, &tree, 0),
        None => lexical_psi(language, text, 0),
    }
}
