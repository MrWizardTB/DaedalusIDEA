//! # daedalus-psi-parser
//!
//! Builds [`daedalus_psi_core::PsiFile`]s from text:
//!
//! - [`parse`]: one shot, `(Language, &str) -> PsiFile`.
//! - [`PsiDocument`]: an edited file. [`PsiDocument::edit`] applies a byte
//!   edit, tells tree-sitter (`InputEdit`) and re-parses reusing the old
//!   tree; [`PsiDocument::psi`] rebuilds the PSI lazily (cached per
//!   version). [`PsiDocument::sync`] follows an editor `TextBuffer`.
//! - [`psi_from_tree`]: PSI from an existing tree (an editor tab's
//!   `Syntax::tree()`), no re-parse.
//!
//! Grammars come from `daedalus_lang::syntax::ts_language`, so the edition
//! gate applies; a language without one gets [`lexical_psi`]. Syntax
//! errors become `PsiKind::Error` elements, the rest of the file stays
//! usable. Structural selection: [`PsiDocument::extend_selection`] is the
//! editor's Ctrl+W (`daedalus_lang::expand`); on bare PSI use
//! `daedalus_psi_core::select`.

mod convert;
mod document;

pub use convert::{classify, psi_from_tree};
pub use document::{PsiDocument, has_grammar, lexical_psi, parse};

#[cfg(test)]
mod tests;
