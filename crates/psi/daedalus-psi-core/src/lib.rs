//! # daedalus-psi-core
//!
//! The PSI (Program Structure Interface) data model of Daedalus, in the
//! spirit of IntelliJ's: a parsed file is a [`PsiFile`] holding the text and
//! an arena of elements; a [`PsiElement`] is a `u32` id into it with a
//! normalized [`PsiKind`], the grammar's raw kind, a byte [`TextRange`], a
//! parent, children and an optional name.
//!
//! - Queries: [`PsiFile::element_at`], [`PsiFile::identifier_at`],
//!   [`PsiFile::ancestors`], [`PsiFile::children`],
//!   [`PsiFile::named_descendants`], [`PsiFile::symbols`],
//!   [`PsiFile::errors`], [`PsiFile::accept`] with a [`PsiVisitor`].
//! - Scopes: [`PsiScope`] (bindings, declarations, `lookup`).
//! - Selection: [`select::extend_selection`], [`select::SelectionStack`].
//! - Files without a grammar: [`lexical::build`].
//!
//! No parser and no I/O here: `daedalus-psi-parser` builds files from
//! tree-sitter trees, `daedalus-psi-index` keeps per-file stubs and
//! `daedalus-psi-resolve` resolves names. This crate depends on nothing.

mod file;
mod kind;
pub mod lexical;
mod range;
mod scope;
pub mod select;

pub use file::{
    Ancestors, Children, PsiBuilder, PsiElement, PsiFile, PsiSymbol, PsiVisitor, RawKind,
    WalkControl,
};
pub use kind::PsiKind;
pub use range::TextRange;
pub use scope::{PsiScope, owner_scope};
