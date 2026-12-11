//! Local History (File › Local History, Alt+Shift+H): the versions of the
//! active file kept on save and before refactorings, compared with the
//! current text in the Diff window and restored into the editor.
//!
//! The store is set up by the app shell ([`AppState::enable_history`], a path
//! only) and opened on the first snapshot, so start-up pays nothing; states
//! made with `AppState::default()` (tests) keep no history.

use std::path::{Path, PathBuf};

use daedalus_history::{Cause, History, Revision};

use crate::command::WindowId;
use crate::state::AppState;

/// Text kept in all (older snapshots are dropped beyond it, the newest
/// version of each file always stays).
pub const MAX_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HistoryAction {
    /// List the versions of the active file.
    Show,
    /// Compare a version with the current text (Diff window).
    Compare(i64),
    /// Put a version into the editor (one undo step; not saved).
    Restore(i64),
}

#[derive(Debug, Default)]
pub struct LocalHistoryUi {
    store: Option<History>,
    pruned: bool,
    /// The file listed, and its versions (newest first).
    pub path: Option<PathBuf>,
    pub revisions: Vec<Revision>,
    pub selected: Option<i64>,
}

impl LocalHistoryUi {
    pub fn enabled(&self) -> bool {
        self.store.is_some()
    }

    /// Keep `text` as a version of `path` (no-op without a store). Old
    /// snapshots are pruned once per session, on the first one.
    fn snapshot(&mut self, path: &Path, text: &str, cause: Cause) -> Result<(), String> {
        let Some(h) = &mut self.store else {
            return Ok(());
        };
        if !self.pruned {
            self.pruned = true;
            h.prune(daedalus_history::KEEP_DAYS, MAX_BYTES)?;
        }
        h.snapshot(path, text, cause).map(drop)
    }

    /// Before a save: what is on disk, if history does not have it (the
    /// first save of the file, or an outside change).
    pub(crate) fn before_save(&mut self, path: &Path) -> Result<(), String> {
        let Some(h) = &mut self.store else {
            return Ok(());
        };
        let Ok(old) = std::fs::read_to_string(path) else {
            return Ok(());
        };
        if h.is_latest(path, &old)? {
            return Ok(());
        }
        self.snapshot(path, &old, Cause::BeforeSave)
    }

    pub(crate) fn after_save(&mut self, path: &Path, text: &str) -> Result<(), String> {
        self.snapshot(path, text, Cause::Save)
    }

    /// Before a refactoring writes `path` on disk.
    pub(crate) fn before_refactor(&mut self, path: &Path, what: &str) -> Result<(), String> {
        if self.store.is_none() {
            return Ok(());
        }
        match std::fs::read_to_string(path) {
            Ok(old) => self.snapshot(path, &old, Cause::Refactor(what.to_owned())),
            Err(_) => Ok(()),
        }
    }
}

impl AppState {
    /// Keep Local History in `dir` (the app shell calls this at start-up;
    /// nothing is read or created until the first save).
    pub fn enable_history(&mut self, dir: impl Into<PathBuf>) {
        self.history.store = Some(History::new(dir));
    }

    pub(crate) fn history_action(&mut self, action: HistoryAction) {
        if let Err(e) = self.history_action_inner(action) {
            self.report(e, true);
        }
    }

    fn history_action_inner(&mut self, action: HistoryAction) -> Result<(), String> {
        match action {
            HistoryAction::Show => {
                self.history_list_active()?;
                self.show_window(WindowId::LocalHistory);
                Ok(())
            }
            HistoryAction::Compare(id) => {
                let (path, old) = self.history_version(id)?;
                let current = self
                    .editors
                    .iter()
                    .find(|t| t.path.as_deref() == Some(path.as_path()))
                    .map(|t| t.buffer.rope().to_string())
                    .or_else(|| std::fs::read_to_string(&path).ok())
                    .unwrap_or_default();
                let name = path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                self.history.selected = Some(id);
                self.diff = Some(crate::git_ui::DiffView::build(
                    path,
                    format!("{name}: version ↔ current"),
                    Some(old),
                    current,
                ));
                self.show_window(WindowId::Diff);
                Ok(())
            }
            HistoryAction::Restore(id) => {
                let (path, old) = self.history_version(id)?;
                self.open_file(&path);
                let tab = self
                    .active_tab_mut()
                    .filter(|t| t.path.as_deref() == Some(path.as_path()))
                    .ok_or("Local History: cannot open the file")?;
                let current = tab.buffer.rope().to_string();
                if current == old {
                    return Err("That version is the current text".into());
                }
                tab.buffer.replace_all(&old);
                tab.sync_syntax();
                self.history
                    .snapshot(&path, &current, Cause::BeforeRestore)?;
                self.history.revisions = self
                    .history
                    .store
                    .as_mut()
                    .map(|h| h.revisions(&path))
                    .transpose()?
                    .unwrap_or_default();
                self.report(
                    "Version restored into the editor (Ctrl+Z undoes it; save to keep it)",
                    false,
                );
                Ok(())
            }
        }
    }

    /// List the active file's versions.
    pub(crate) fn history_list_active(&mut self) -> Result<(), String> {
        let path = self
            .active_tab()
            .and_then(|t| t.path.clone())
            .ok_or("Local History: open a saved file first")?;
        let store = self
            .history
            .store
            .as_mut()
            .ok_or("Local History is off in this window")?;
        self.history.revisions = store.revisions(&path)?;
        self.history.selected = self.history.revisions.first().map(|r| r.id);
        self.history.path = Some(path);
        Ok(())
    }

    fn history_version(&mut self, id: i64) -> Result<(PathBuf, String), String> {
        let path = self
            .history
            .path
            .clone()
            .ok_or("Local History: no file listed")?;
        let store = self
            .history
            .store
            .as_mut()
            .ok_or("Local History is off in this window")?;
        Ok((path, store.read(id)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("history-state-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// Save twice, list, compare, restore (undoable), and nothing kept when
    /// history is off.
    #[test]
    fn save_list_compare_restore() {
        // Not in Daedalus Academy (education edition).
        if crate::edition::is_edu() {
            return;
        }
        let root = tmp("flow");
        let file = root.join("notes.txt");
        std::fs::write(&file, "first\n").unwrap();
        let mut s = AppState::default();
        s.open_file(&file);
        s.apply(Command::Edit(crate::EditorAction::Insert("x".into())));
        s.apply(Command::Save);
        assert!(!root.join("history").exists(), "no history unless enabled");

        s.enable_history(root.join("history"));
        assert!(!root.join("history").exists(), "enabling reads nothing");
        s.apply(Command::Edit(crate::EditorAction::Insert("y".into())));
        s.apply(Command::Save);
        s.apply(Command::History(HistoryAction::Show));
        let causes: Vec<String> = s
            .history
            .revisions
            .iter()
            .map(|r| r.cause.label())
            .collect();
        assert_eq!(causes, ["Saved", "Before save (on disk)"]);
        let older = s.history.revisions[1].id;

        s.apply(Command::History(HistoryAction::Compare(older)));
        assert!(s.diff.is_some());

        s.apply(Command::History(HistoryAction::Restore(older)));
        let text = s.active_tab().unwrap().buffer.rope().to_string();
        assert_eq!(text, "xfirst\n");
        assert_eq!(
            s.history.revisions.len(),
            2,
            "the replaced text equals the saved version"
        );
        s.apply(Command::Edit(crate::EditorAction::Undo));
        assert_eq!(
            s.active_tab().unwrap().buffer.rope().to_string(),
            "xyfirst\n"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
