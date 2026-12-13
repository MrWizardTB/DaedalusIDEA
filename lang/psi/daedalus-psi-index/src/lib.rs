//! # daedalus-psi-index
//!
//! The stub index: per file `(path, stamp) -> Vec<Stub>` where a [`Stub`]
//! is a declaration (name, [`daedalus_psi_core::PsiKind`], range, line,
//! container name) taken from [`daedalus_psi_core::PsiFile::symbols`].
//!
//! - [`StubIndex`]: in memory; [`StubIndex::refresh`] walks a file list
//!   (re-parsing only changed files: mtime/length, then content hash),
//!   [`StubIndex::update_file`] / [`StubIndex::index_text`] update one
//!   file, [`StubIndex::query`] ranks names fuzzily across the project.
//! - [`StubStore`]: SQLite persistence at a caller-given path (whole
//!   index or one file at a time); [`StubIndex::load`] / [`StubIndex::save`].

pub mod fuzzy;
mod index;
mod store;
mod stub;

pub use index::{MAX_FILE_BYTES, MAX_PARSED_FILES, RefreshStats, StubHit, StubIndex, indexable};
pub use store::{StoreError, StubStore};
pub use stub::{FileStamp, FileStubs, Stub, content_hash, stubs_of};

#[cfg(test)]
mod tests;
