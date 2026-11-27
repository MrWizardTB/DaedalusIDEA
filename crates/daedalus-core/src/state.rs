//! [`AppState`]: the single source of truth every window renders from.
//!
//! Windows are stateless views: they read `AppState` and push [`Command`]s.
//! [`AppState::apply`] is the reducer for commands that only touch state;
//! commands needing the outside world (file dialogs, processes, clipboard,
//! quitting) are handed back to the app layer.

use std::path::PathBuf;

use crate::buffer::TextBuffer;
use crate::command::{Command, EditorAction, Placement, WindowId};
use crate::language::Language;
use crate::project::{NodeId, NodeKind, ProjectTree};

#[derive(Clone, Debug)]
pub struct EditorTab {
    pub title: String,
    pub path: Option<PathBuf>,
    pub buffer: TextBuffer,
    pub language: Language,
    /// Set when the caret moved by keyboard so the view scrolls it into view.
    pub reveal_cursor: bool,
}

impl EditorTab {
    pub fn new(title: impl Into<String>, path: Option<PathBuf>, buffer: TextBuffer) -> Self {
        let title = title.into();
        let language = path
            .as_deref()
            .map(Language::from_path)
            .unwrap_or_else(|| Language::from_path(title.as_ref()));
        Self {
            title,
            path,
            buffer,
            language,
            reveal_cursor: false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConsoleKind {
    #[default]
    Normal,
    Dim,
    Success,
    Warning,
    Error,
    Info,
}

#[derive(Clone, Debug)]
pub struct ConsoleLine {
    pub kind: ConsoleKind,
    pub text: String,
}

impl ConsoleLine {
    pub fn new(kind: ConsoleKind, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum RunStatus {
    #[default]
    Idle,
    Running,
    Finished {
        secs: f32,
        success: bool,
    },
}

#[derive(Clone, Debug, Default)]
pub struct RunState {
    pub config_name: String,
    pub status: RunStatus,
    pub console: Vec<ConsoleLine>,
}

#[derive(Clone, Debug, Default)]
pub struct ProjectInfo {
    pub name: String,
    pub root: Option<PathBuf>,
}

#[derive(Clone, Debug)]
pub struct LayoutState {
    pub left: Option<WindowId>,
    pub bottom: Option<WindowId>,
    pub right: Option<WindowId>,
    pub bottom_maximized: bool,
    pub minimap: bool,
}

impl Default for LayoutState {
    fn default() -> Self {
        Self {
            left: Some(WindowId::Project),
            bottom: Some(WindowId::Run),
            right: None,
            bottom_maximized: false,
            minimap: true,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StatusInfo {
    pub branch: String,
    pub activity: String,
    /// Resident memory of the IDE process, in MiB.
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
}

#[derive(Debug, Default)]
pub struct AppState {
    pub project: ProjectInfo,
    pub tree: ProjectTree,
    pub selected_node: Option<NodeId>,
    pub editors: Vec<EditorTab>,
    pub active_editor: Option<usize>,
    pub layout: LayoutState,
    /// Open modal dialog, if any.
    pub dialog: Option<WindowId>,
    pub search_open: bool,
    pub welcome: bool,
    pub run: RunState,
    pub status: StatusInfo,
    /// Text the app layer should put on the system clipboard.
    pub clipboard_out: Option<String>,
}

impl AppState {
    pub fn active_tab(&self) -> Option<&EditorTab> {
        self.editors.get(self.active_editor?)
    }

    pub fn active_tab_mut(&mut self) -> Option<&mut EditorTab> {
        self.editors.get_mut(self.active_editor?)
    }

    pub fn is_window_open(&self, w: WindowId) -> bool {
        match w.placement() {
            Placement::Screen => self.welcome,
            Placement::Dialog => self.dialog == Some(w),
            Placement::Overlay => self.search_open,
            Placement::Left => self.layout.left == Some(w),
            Placement::Bottom => self.layout.bottom == Some(w),
            Placement::Right => self.layout.right == Some(w),
        }
    }

    pub fn open_tab(&mut self, tab: EditorTab) {
        if let Some(i) = self
            .editors
            .iter()
            .position(|t| tab.path.is_some() && t.path == tab.path)
        {
            self.active_editor = Some(i);
            return;
        }
        self.editors.push(tab);
        self.active_editor = Some(self.editors.len() - 1);
    }

    /// Apply a command. Returns it back when it needs the app layer
    /// (I/O, processes, clipboard, window management).
    pub fn apply(&mut self, cmd: Command) -> Option<Command> {
        match cmd {
            Command::ActivateTab(i) if i < self.editors.len() => self.active_editor = Some(i),
            Command::ActivateTab(_) => {}
            Command::CloseTab(i) => self.close_tab(i),
            Command::CloseActiveTab => {
                if let Some(i) = self.active_editor {
                    self.close_tab(i);
                }
            }
            Command::NextTab | Command::PrevTab => {
                let n = self.editors.len();
                if let (Some(i), true) = (self.active_editor, n > 0) {
                    let step = if cmd == Command::NextTab { 1 } else { n - 1 };
                    self.active_editor = Some((i + step) % n);
                }
            }
            Command::Edit(action) => self.edit(action),
            Command::Copy | Command::Cut => {
                let cut = cmd == Command::Cut;
                if let Some(tab) = self.active_tab_mut()
                    && let Some(text) = tab.buffer.selected_text()
                {
                    if cut {
                        tab.buffer.delete_selection();
                    }
                    self.clipboard_out = Some(text);
                }
            }
            Command::Paste(text) => self.edit(EditorAction::Insert(text)),
            Command::ToggleNode(id) => self.tree.toggle(id),
            Command::SelectNode(id) => self.selected_node = Some(id),
            Command::OpenNode(id) => {
                self.selected_node = Some(id);
                let node = self.tree.node(id);
                match (node.kind, node.path.clone()) {
                    (NodeKind::File, Some(path)) => return Some(Command::OpenFile(path)),
                    (NodeKind::File, None) => self.open_placeholder_file(id),
                    _ => self.tree.toggle(id),
                }
            }
            Command::ShowWindow(w) => self.show_window(w),
            Command::ToggleWindow(w) => {
                if self.is_window_open(w) {
                    self.close_window(w);
                } else {
                    self.show_window(w);
                }
            }
            Command::CloseWindow(w) => self.close_window(w),
            Command::HideActiveToolWindows => {
                if self.search_open {
                    self.search_open = false;
                } else if self.dialog.is_some() {
                    self.dialog = None;
                } else {
                    self.layout.left = None;
                    self.layout.bottom = None;
                    self.layout.right = None;
                }
            }
            Command::ToggleMaximizeBottom => {
                if self.layout.bottom.is_some() {
                    self.layout.bottom_maximized = !self.layout.bottom_maximized;
                }
            }
            Command::ToggleMinimap => self.layout.minimap = !self.layout.minimap,
            Command::NewProject => self.dialog = Some(WindowId::NewProject),
            Command::CloseProject => self.welcome = true,
            other => return Some(other),
        }
        None
    }

    fn edit(&mut self, action: EditorAction) {
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        let b = &mut tab.buffer;
        const PAGE: isize = 30;
        match action {
            EditorAction::Insert(text) => b.insert_at_cursor(&text),
            EditorAction::Newline => b.insert_newline(),
            EditorAction::Backspace => b.backspace(),
            EditorAction::Delete => b.delete_forward(),
            EditorAction::Left { extend, word } => {
                if word {
                    b.move_word(false, extend)
                } else {
                    b.move_left(extend)
                }
            }
            EditorAction::Right { extend, word } => {
                if word {
                    b.move_word(true, extend)
                } else {
                    b.move_right(extend)
                }
            }
            EditorAction::Up { extend } => b.move_vertical(-1, extend),
            EditorAction::Down { extend } => b.move_vertical(1, extend),
            EditorAction::PageUp { extend } => b.move_vertical(-PAGE, extend),
            EditorAction::PageDown { extend } => b.move_vertical(PAGE, extend),
            EditorAction::Home { extend } => b.move_line_start(extend),
            EditorAction::End { extend } => b.move_line_end(extend),
            EditorAction::SelectAll => b.select_all(),
            EditorAction::SetCursor { char_idx, extend } => {
                b.set_cursor(char_idx, extend);
                return;
            }
            // placeholder: undo history wired in milestone 2
            EditorAction::Undo | EditorAction::Redo => return,
        }
        tab.reveal_cursor = true;
    }

    fn close_tab(&mut self, i: usize) {
        if i >= self.editors.len() {
            return;
        }
        self.editors.remove(i);
        self.active_editor = match self.active_editor {
            _ if self.editors.is_empty() => None,
            Some(a) if a > i || a >= self.editors.len() => Some(a.saturating_sub(1)),
            a => a,
        };
    }

    fn show_window(&mut self, w: WindowId) {
        match w.placement() {
            Placement::Screen => self.welcome = true,
            Placement::Dialog => self.dialog = Some(w),
            Placement::Overlay => self.search_open = true,
            Placement::Left => self.layout.left = Some(w),
            Placement::Bottom => self.layout.bottom = Some(w),
            Placement::Right => self.layout.right = Some(w),
        }
    }

    fn close_window(&mut self, w: WindowId) {
        if !self.is_window_open(w) {
            return;
        }
        match w.placement() {
            Placement::Screen => self.welcome = false,
            Placement::Dialog => self.dialog = None,
            Placement::Overlay => self.search_open = false,
            Placement::Left => self.layout.left = None,
            Placement::Bottom => {
                self.layout.bottom = None;
                self.layout.bottom_maximized = false;
            }
            Placement::Right => self.layout.right = None,
        }
    }

    // placeholder: real files are opened from disk in milestone 2
    fn open_placeholder_file(&mut self, id: NodeId) {
        let name = self.tree.node(id).name.clone();
        let text = crate::placeholder::file_text(&name);
        self.open_tab(EditorTab::new(name, None, TextBuffer::from_text(text)));
    }

    /// State matching the Main window artboard.
    // placeholder: replaced by an opened project in milestone 2
    pub fn placeholder() -> Self {
        use crate::placeholder as ph;
        let mut s = Self {
            project: ProjectInfo {
                name: "labyrinth-core".into(),
                root: None,
            },
            tree: ProjectTree::placeholder(),
            run: RunState {
                config_name: "MazeApp".into(),
                status: RunStatus::Finished {
                    secs: 1.4,
                    success: true,
                },
                console: ph::run_console(),
            },
            status: StatusInfo {
                branch: "main".into(),
                activity: "Indexing finished".into(),
                memory_used_mb: 0,
                memory_total_mb: 0,
            },
            ..Self::default()
        };
        for name in ["ThreadSolver.kt", "MazeRenderer.kt", "build.gradle.kts"] {
            s.editors.push(EditorTab::new(
                name,
                None,
                TextBuffer::from_text(ph::file_text(name)),
            ));
        }
        s.active_editor = Some(0);
        s.selected_node = s
            .tree
            .nodes
            .iter()
            .position(|n| n.name == "ThreadSolver.kt");
        if let Some(tab) = s.editors.first_mut() {
            // Caret on `carve`, so the current-line highlight is visible.
            let idx = tab
                .buffer
                .char_idx(crate::buffer::LineCol { line: 10, col: 8 });
            tab.buffer.set_cursor(idx, false);
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn show_and_toggle_windows_by_placement() {
        let mut s = AppState::default();
        s.apply(Command::ShowWindow(WindowId::Terminal));
        assert_eq!(s.layout.bottom, Some(WindowId::Terminal));
        s.apply(Command::ToggleWindow(WindowId::Terminal));
        assert_eq!(s.layout.bottom, None);
        s.apply(Command::ShowWindow(WindowId::Settings));
        assert_eq!(s.dialog, Some(WindowId::Settings));
        s.apply(Command::HideActiveToolWindows);
        assert_eq!(s.dialog, None);
        s.apply(Command::ToggleWindow(WindowId::SearchEverywhere));
        assert!(s.search_open);
        // Closing a window that is not open leaves the slot alone.
        s.apply(Command::ShowWindow(WindowId::Gradle));
        s.apply(Command::CloseWindow(WindowId::Database));
        assert_eq!(s.layout.right, Some(WindowId::Gradle));
    }

    #[test]
    fn effects_are_returned_to_the_app() {
        let mut s = AppState::default();
        assert_eq!(s.apply(Command::Quit), Some(Command::Quit));
        assert_eq!(s.apply(Command::Run), Some(Command::Run));
        assert_eq!(s.apply(Command::ToggleMinimap), None);
    }

    #[test]
    fn tabs_close_and_cycle() {
        let mut s = AppState::placeholder();
        assert_eq!(s.editors.len(), 3);
        s.apply(Command::ActivateTab(2));
        s.apply(Command::NextTab);
        assert_eq!(s.active_editor, Some(0));
        s.apply(Command::PrevTab);
        assert_eq!(s.active_editor, Some(2));
        s.apply(Command::CloseTab(2));
        assert_eq!(s.active_editor, Some(1));
        s.apply(Command::CloseTab(0));
        assert_eq!(s.active_editor, Some(0));
        assert_eq!(s.editors[0].title, "MazeRenderer.kt");
        s.apply(Command::CloseActiveTab);
        assert_eq!(s.active_editor, None);
    }

    #[test]
    fn edits_and_clipboard_go_through_the_bus() {
        let mut s = AppState::default();
        s.open_tab(EditorTab::new("a.rs", None, TextBuffer::default()));
        s.apply(Command::Edit(EditorAction::Insert("hello".into())));
        s.apply(Command::Edit(EditorAction::SelectAll));
        s.apply(Command::Cut);
        assert_eq!(s.clipboard_out.take().as_deref(), Some("hello"));
        assert_eq!(s.active_tab().unwrap().buffer.len_chars(), 0);
        s.apply(Command::Paste("again".into()));
        assert_eq!(s.active_tab().unwrap().buffer.rope().to_string(), "again");
    }

    #[test]
    fn opening_placeholder_node_opens_a_tab() {
        let mut s = AppState::placeholder();
        let main = s
            .tree
            .nodes
            .iter()
            .position(|n| n.name == "Main.kt")
            .unwrap();
        s.apply(Command::OpenNode(main));
        assert_eq!(s.active_tab().unwrap().title, "Main.kt");
        let dirs = s.tree.nodes.iter().position(|n| n.name == "model").unwrap();
        s.apply(Command::OpenNode(dirs));
        assert!(s.tree.node(dirs).expanded);
    }
}
