//! Daedalus Academy: the tutorial library, built only into the Academy
//! edition (`edition-academy`). The professional editions never link it.
//!
//! - [`library`]: tutorials, chapters, runnable examples, quizzes and the
//!   Try-it runners;
//! - [`markdown`]: chapter pages;
//! - [`store`]: reading progress and the Daedalus Learn v4 import.
//!
//! Nothing here runs until the library is first opened: the catalog is
//! parsed and the store opened on demand.

pub mod library;
pub mod markdown;
pub mod store;

pub use library::{Example, Piece, Question, Tutorial};

#[cfg(test)]
mod tests;
