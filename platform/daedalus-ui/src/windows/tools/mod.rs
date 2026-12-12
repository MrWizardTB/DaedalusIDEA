//! Tool windows: terminal, debugger, profiler, database, plugins, settings.

#[cfg(feature = "academy")]
pub mod academy;
pub mod ai;
pub mod database;
pub mod debugger;
pub mod doctor;
pub mod embedded;
pub mod plugins;
pub mod profiler;
pub mod repl;
pub mod settings;
pub mod settings_extra;
pub mod terminal;
pub mod website;
