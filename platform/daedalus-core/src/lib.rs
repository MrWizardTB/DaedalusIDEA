//! State layer of Daedalus: the command bus, the application state every
//! window renders from, and the reducers that change it. The UI talks to
//! this crate only; it re-exports the language and service layers under
//! their old paths (`daedalus_core::lsp`, `daedalus_core::buffer`, …), so
//! the UI never depends on them directly. No UI code lives here.

// Lower layers, under the same paths as inside this crate.
pub use daedalus_lang::{
    buffer, diff, edition, expand, file_ops, file_templates, index, intellisense, language,
    lexical, ls_nav, more_languages, outline, project, servers, shared_plugins, starters, syntax,
};
pub use daedalus_services::{
    build, config, dap, database, dev_tools, doctor, embedded, live_edit, ls_server, lsp, mysql,
    new_project, ordered_console, passive_vfs, postgres, run, server_registry, settings, structure,
    supervisor, terminal, themes, toolchains, updates, vcs, website, welcome,
};

#[cfg(feature = "academy")]
pub mod academy_state;
pub mod ai_state;
/// The Academy library (course model, Markdown, store), for the UI.
#[cfg(feature = "academy")]
pub use daedalus_academy as academy;
pub mod bookmarks;
pub mod cargo;
pub mod command;
pub mod db_ui;
pub mod debug_state;
pub mod doctor_state;
pub mod embedded_state;
pub mod git_ui;
pub mod gradle;
pub mod history_state;
pub mod insight_state;
pub mod intentions_state;
pub mod maven;
pub mod plugins;
pub mod profiler;
pub mod psi_search;
pub mod psi_state;
pub mod refactor_state;
pub mod repl_state;
pub mod scratch;
pub mod search;
pub mod splash_state;
pub mod state;
pub mod text_ops;
pub mod update_state;
pub mod website_state;

#[cfg(test)]
mod isolation_tests;

pub use buffer::{LineCol, LineEnding, TextBuffer};
pub use command::{
    BookmarkAction, BrowsePurpose, CargoAction, Command, CommandBus, DapRequest, DbAction,
    DebugAction, DiffAction, EditorAction, FileAction, GradleAction, InsightAction, MavenAction,
    Placement, PluginAction, ProfilerAction, RunConfigAction, StructureAction, StructurePage,
    StructureViewAction, VcsAction, WindowId, WizardAction,
};
pub use language::Language;
pub use project::{NodeId, NodeKind, ProjectTree};
pub use state::AppState;
/// The PSI layer (data model, parser, stub index, resolve), for the UI and
/// other crates above core.
pub use {
    daedalus_psi_core as psi, daedalus_psi_index as psi_index, daedalus_psi_parser as psi_parser,
    daedalus_psi_resolve as psi_resolve,
};
pub use {
    daedalus_psi_inject as psi_inject, daedalus_psi_inspections as psi_inspections,
    daedalus_psi_refactor as psi_refactor,
};
