//! Core of daedalusIDEA: project model, editor buffer, command bus and the
//! application state every window renders from. No UI code lives here.

pub mod buffer;
pub mod command;
pub mod language;
pub mod placeholder;
pub mod project;
pub mod state;
pub mod syntax;

pub use buffer::{LineCol, LineEnding, TextBuffer};
pub use command::{Command, CommandBus, EditorAction, Placement, WindowId};
pub use language::Language;
pub use project::{NodeId, NodeKind, ProjectTree};
pub use state::AppState;
