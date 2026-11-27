//! [`AppState`]: the single source of truth every window renders from.
//!
//! Windows are stateless views: they read `AppState` and push [`Command`]s.
//! [`AppState::apply`] is the reducer for commands that only touch state;
//! commands needing the outside world (file dialogs, processes, clipboard,
//! quitting) are handed back to the app layer.

use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::buffer::{LineCol, TextBuffer};
use crate::command::{Command, EditorAction, Placement, WindowId};
use crate::config::{Config, unix_now};
use crate::index::{ProjectIndex, SymbolKind};
use crate::language::Language;
use crate::project::{NodeId, NodeKind, ProjectTree};
use crate::search::{Candidate, Category, Target};
use crate::settings::{self as settings_reg, SettingsPage};
use crate::syntax::Syntax;

/// Files larger than this are refused (the editor is not a hex viewer).
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Debug)]
pub struct EditorTab {
    pub title: String,
    pub path: Option<PathBuf>,
    pub buffer: TextBuffer,
    pub language: Language,
    /// Parse tree for highlighting; `None` for languages without a grammar.
    pub syntax: Option<Syntax>,
}

impl EditorTab {
    pub fn new(title: impl Into<String>, path: Option<PathBuf>, mut buffer: TextBuffer) -> Self {
        let title = title.into();
        let language = path
            .as_deref()
            .map(Language::from_path)
            .unwrap_or_else(|| Language::from_path(title.as_ref()));
        let syntax = Syntax::new(language, &mut buffer);
        Self {
            title,
            path,
            buffer,
            language,
            syntax,
        }
    }

    /// Read a file from disk.
    pub fn open(path: &Path) -> io::Result<Self> {
        let meta = std::fs::metadata(path)?;
        if meta.len() > MAX_FILE_BYTES {
            return Err(io::Error::other(format!(
                "file is too large ({} MB)",
                meta.len() / (1024 * 1024)
            )));
        }
        let mut bytes = Vec::with_capacity(meta.len() as usize);
        std::fs::File::open(path)?.read_to_end(&mut bytes)?;
        if bytes[..bytes.len().min(8192)].contains(&0) {
            return Err(io::Error::other("binary file"));
        }
        let buffer = TextBuffer::from_reader(bytes.as_slice())
            .map_err(|_| io::Error::other("file is not valid UTF-8"))?;
        let title = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(Self::new(title, Some(path.to_path_buf()), buffer))
    }

    /// Write the buffer to its path atomically (temp file + rename).
    pub fn save(&mut self) -> io::Result<()> {
        let Some(path) = self.path.clone() else {
            return Err(io::Error::other("this tab has no file on disk"));
        };
        let dir = path.parent().unwrap_or(Path::new("."));
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let tmp = dir.join(format!(".{name}.daedalus-tmp"));
        let result = (|| {
            let mut file = std::fs::File::create(&tmp)?;
            self.buffer.write_to(io::BufWriter::new(&mut file))?;
            file.sync_all()?;
            if let Ok(meta) = std::fs::metadata(&path) {
                std::fs::set_permissions(&tmp, meta.permissions())?;
            }
            std::fs::rename(&tmp, &path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        result?;
        self.buffer.mark_saved();
        Ok(())
    }

    /// Feed buffer edits to the parse tree.
    pub fn sync_syntax(&mut self) {
        match &mut self.syntax {
            Some(s) => s.update(&mut self.buffer),
            None => {
                self.buffer.take_edits();
            }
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
}

impl Default for LayoutState {
    fn default() -> Self {
        Self {
            left: Some(WindowId::Project),
            bottom: Some(WindowId::Run),
            right: None,
            bottom_maximized: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct StatusInfo {
    pub branch: String,
    pub activity: String,
    /// `activity` describes a failure.
    pub error: bool,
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
    /// File > Open dialog is showing.
    pub open_dialog: bool,
    /// Tab waiting for a save / discard answer before closing.
    pub pending_close: Option<usize>,
    /// Exit waiting for a save / discard answer.
    pub pending_quit: bool,
    /// Applied user settings.
    pub config: Config,
    /// Settings dialog: selected page and the draft being edited.
    pub settings: SettingsUi,
    /// Search index of the open project.
    pub index: ProjectIndex,
    pub indexing: bool,
    /// Effects queued by the command being applied.
    effects: Vec<Command>,
}

#[derive(Clone, Debug, Default)]
pub struct SettingsUi {
    pub page: SettingsPage,
    pub draft: Option<Config>,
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

    pub fn report(&mut self, message: impl Into<String>, error: bool) {
        self.status.activity = message.into();
        self.status.error = error;
    }

    pub fn has_unsaved(&self) -> bool {
        self.editors.iter().any(|t| t.buffer.is_dirty())
    }

    /// Open a project directory: scan its tree and close all tabs.
    pub fn open_project(&mut self, path: &Path) -> io::Result<()> {
        let tree = ProjectTree::scan(path)?;
        let root_node = tree.node(tree.roots[0]);
        self.project = ProjectInfo {
            name: root_node.name.clone(),
            root: root_node.path.clone(),
        };
        self.tree = tree;
        self.selected_node = None;
        self.editors.clear();
        self.active_editor = None;
        self.pending_close = None;
        self.welcome = false;
        self.open_dialog = false;
        // placeholder: run configurations are detected in milestone 4
        self.run = RunState {
            config_name: self.project.name.clone(),
            ..RunState::default()
        };
        self.status.branch = self
            .project
            .root
            .as_deref()
            .and_then(read_git_branch)
            .unwrap_or_default();
        let name = self.project.name.clone();
        if let Some(root) = self.project.root.clone() {
            self.config.touch_recent(&root, &name, unix_now());
            self.index = ProjectIndex::default();
            self.indexing = true;
            self.effects.push(Command::SaveConfig);
            self.effects.push(Command::IndexProject(root));
        }
        self.report(format!("Opened {name} · Indexing…"), false);
        Ok(())
    }

    pub fn open_file(&mut self, path: &Path) {
        if let Some(i) = self
            .editors
            .iter()
            .position(|t| t.path.as_deref() == Some(path))
        {
            self.active_editor = Some(i);
            return;
        }
        match EditorTab::open(path) {
            Ok(tab) => {
                self.open_tab(tab);
                self.selected_node = self.tree.reveal(path).or(self.selected_node);
            }
            Err(e) => self.report(format!("Cannot open {}: {e}", path.display()), true),
        }
    }

    fn save_tab(&mut self, i: usize) -> bool {
        let Some(tab) = self.editors.get_mut(i) else {
            return false;
        };
        let title = tab.title.clone();
        match tab.save() {
            Ok(()) => {
                self.report(format!("Saved {title}"), false);
                true
            }
            Err(e) => {
                self.report(format!("Cannot save {title}: {e}"), true);
                false
            }
        }
    }

    fn save_all(&mut self) -> bool {
        let mut ok = true;
        let mut saved = 0;
        for i in 0..self.editors.len() {
            if self.editors[i].buffer.is_dirty() {
                ok &= self.save_tab(i);
                saved += 1;
            }
        }
        if ok && saved > 1 {
            self.report(format!("Saved {saved} files"), false);
        }
        ok
    }

    /// Apply a command. Returns the effects that need the app layer
    /// (processes, clipboard, files outside the project, window management).
    pub fn apply(&mut self, cmd: Command) -> Vec<Command> {
        if let Some(effect) = self.apply_inner(cmd) {
            self.effects.push(effect);
        }
        if let Some(tab) = self.active_tab_mut() {
            tab.sync_syntax();
        }
        std::mem::take(&mut self.effects)
    }

    /// Search Everywhere candidates from the project index and settings
    /// (the UI adds its menu actions).
    pub fn search_candidates(&self) -> Vec<Candidate> {
        let root = &self.index.root;
        let mut out = Vec::new();
        for file in &self.index.symbols {
            let shown = file.path.display().to_string();
            for sym in &file.symbols {
                let (category, badge, label) = match sym.kind {
                    SymbolKind::Class => (Category::Classes, 'C', sym.name.clone()),
                    SymbolKind::Function => (Category::Symbols, 'f', sym.name.clone()),
                };
                let kind = if sym.kind == SymbolKind::Class {
                    "Class"
                } else {
                    "Function"
                };
                let detail = match &sym.container {
                    Some(c) => format!("{kind} · {c} · {shown}:{}", sym.line + 1),
                    None => format!("{kind} · {shown}:{}", sym.line + 1),
                };
                out.push(Candidate {
                    category,
                    badge,
                    label,
                    detail,
                    target: Target::Location {
                        path: root.join(&file.path),
                        line: sym.line,
                    },
                });
            }
        }
        for rel in &self.index.files {
            let name = rel
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let dir = rel
                .parent()
                .map(|p| p.display().to_string())
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| "project root".into());
            out.push(Candidate {
                category: Category::Files,
                badge: 'F',
                label: name,
                detail: format!("File · {dir}"),
                target: Target::File(root.join(rel)),
            });
        }
        for d in settings_reg::DEFS {
            let crumb = d.page.breadcrumb();
            let trail = if crumb.is_empty() {
                d.page.title().to_owned()
            } else {
                format!("{crumb} › {}", d.page.title())
            };
            out.push(Candidate {
                category: Category::Settings,
                badge: 'P',
                label: d.label.to_owned(),
                detail: format!("Settings · {trail}"),
                target: Target::Settings(d.page),
            });
        }
        for page in SettingsPage::ALL {
            out.push(Candidate {
                category: Category::Settings,
                badge: 'P',
                label: format!("Preferences › {}", page.title()),
                detail: "Settings".into(),
                target: Target::Settings(page),
            });
        }
        out
    }

    fn apply_inner(&mut self, cmd: Command) -> Option<Command> {
        match cmd {
            Command::OpenProjectDialog => self.open_dialog = true,
            Command::CloseOpenDialog => self.open_dialog = false,
            Command::OpenProject(path) => {
                if let Err(e) = self.open_project(&path) {
                    self.report(format!("Cannot open {}: {e}", path.display()), true);
                }
            }
            Command::OpenFile(path) => self.open_file(&path),
            Command::OpenFileAt { path, line } => {
                self.open_file(&path);
                if let Some(tab) = self.active_tab_mut()
                    && tab.path.as_deref() == Some(path.as_path())
                {
                    let idx = tab.buffer.char_idx(LineCol { line, col: 0 });
                    tab.buffer.set_cursor(idx, false);
                    tab.buffer.move_line_start(false);
                }
            }
            Command::ShowSettingsPage(page) => {
                self.show_window(WindowId::Settings);
                self.settings.page = page;
            }
            Command::SelectSettingsPage(page) => self.settings.page = page,
            Command::SetSetting { id, value } => {
                if let Some(draft) = &mut self.settings.draft {
                    draft.set(id, value);
                }
            }
            Command::ApplySettings | Command::SettingsOk => {
                if let Some(draft) = &self.settings.draft
                    && *draft != self.config
                {
                    self.config = draft.clone();
                    self.effects.push(Command::SaveConfig);
                }
                if cmd == Command::SettingsOk {
                    self.close_window(WindowId::Settings);
                }
            }
            Command::IndexReady(index) => {
                if Some(&index.root) == self.project.root.as_ref() {
                    let truncated = index.truncated;
                    self.index = *index;
                    self.indexing = false;
                    let msg = if truncated {
                        "Indexing finished (file limit reached)"
                    } else {
                        "Indexing finished"
                    };
                    self.report(msg, false);
                }
            }
            Command::Save => {
                if let Some(i) = self.active_editor {
                    self.save_tab(i);
                }
            }
            Command::SaveAll => {
                self.save_all();
            }
            Command::Quit => {
                if self.has_unsaved() {
                    self.pending_quit = true;
                } else {
                    return Some(Command::ForceQuit);
                }
            }
            Command::ConfirmQuit { save } => {
                self.pending_quit = false;
                if !save || self.save_all() {
                    return Some(Command::ForceQuit);
                }
            }
            Command::ConfirmCloseTab { save } => {
                if let Some(i) = self.pending_close.take()
                    && (!save || self.save_tab(i))
                {
                    self.close_tab(i);
                }
            }
            Command::CancelPendingClose => {
                self.pending_close = None;
                self.pending_quit = false;
            }
            Command::ActivateTab(i) if i < self.editors.len() => self.active_editor = Some(i),
            Command::ActivateTab(_) => {}
            Command::CloseTab(i) => self.request_close(i),
            Command::CloseActiveTab => {
                if let Some(i) = self.active_editor {
                    self.request_close(i);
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
            Command::ToggleMinimap => {
                self.config.editor.show_minimap = !self.config.editor.show_minimap;
                self.effects.push(Command::SaveConfig);
            }
            Command::NewProject => self.dialog = Some(WindowId::NewProject),
            Command::CloseProject => self.welcome = true,
            // The app layer turns these into viewport commands.
            Command::ForceQuit
            | Command::PasteFromClipboard
            | Command::SaveConfig
            | Command::IndexProject(_) => return Some(cmd),
            other => return Some(other),
        }
        None
    }

    fn edit(&mut self, action: EditorAction) {
        if action == EditorAction::Indent {
            let unit = self.config.editor.indent_unit();
            if let Some(tab) = self.active_tab_mut() {
                tab.buffer.insert_at_cursor(&unit);
            }
            return;
        }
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
            EditorAction::Indent => unreachable!("handled above"),
            EditorAction::SetCursor { char_idx, extend } => b.set_cursor(char_idx, extend),
            EditorAction::SelectWord { char_idx } => b.select_word_at(char_idx),
            EditorAction::Undo => {
                b.undo();
            }
            EditorAction::Redo => {
                b.redo();
            }
        }
    }

    fn request_close(&mut self, i: usize) {
        match self.editors.get(i) {
            Some(t) if t.buffer.is_dirty() => self.pending_close = Some(i),
            Some(_) => self.close_tab(i),
            None => {}
        }
    }

    fn close_tab(&mut self, i: usize) {
        if i >= self.editors.len() {
            return;
        }
        if let Some(p) = self.pending_close {
            self.pending_close = match p.cmp(&i) {
                std::cmp::Ordering::Equal => None,
                std::cmp::Ordering::Greater => Some(p - 1),
                std::cmp::Ordering::Less => Some(p),
            };
        }
        self.editors.remove(i);
        self.active_editor = match self.active_editor {
            _ if self.editors.is_empty() => None,
            Some(a) if a > i || a >= self.editors.len() => Some(a.saturating_sub(1)),
            a => a,
        };
    }

    fn show_window(&mut self, w: WindowId) {
        if w == WindowId::Settings && self.dialog != Some(w) {
            self.settings.draft = Some(self.config.clone());
        }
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
        if w == WindowId::Settings {
            self.settings.draft = None;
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

    // placeholder: sample-project files (no path on disk) until the Welcome screen in milestone 6
    fn open_placeholder_file(&mut self, id: NodeId) {
        let name = self.tree.node(id).name.clone();
        let text = crate::placeholder::file_text(&name);
        self.open_tab(EditorTab::new(name, None, TextBuffer::from_text(text)));
    }

    /// State matching the Main window artboard.
    // placeholder: shown without a project argument until the Welcome screen in milestone 6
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
                error: false,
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

/// Current branch from `.git/HEAD`, without libgit2.
// placeholder: replaced by git2 in milestone 7
fn read_git_branch(root: &Path) -> Option<String> {
    let head = std::fs::read_to_string(root.join(".git/HEAD")).ok()?;
    Some(match head.trim().strip_prefix("ref: refs/heads/") {
        Some(branch) => branch.to_owned(),
        None => head.trim().chars().take(7).collect(),
    })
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
        assert_eq!(s.apply(Command::Quit), vec![Command::ForceQuit]);
        assert_eq!(s.apply(Command::Run), vec![Command::Run]);
        assert_eq!(s.apply(Command::ToggleMinimap), vec![Command::SaveConfig]);
        assert!(s.apply(Command::NextTab).is_empty());
    }

    #[test]
    fn settings_draft_apply_ok_cancel() {
        use crate::settings::SettingValue;
        let mut s = AppState::default();
        s.apply(Command::ShowSettingsPage(SettingsPage::Editor));
        assert_eq!(s.settings.page, SettingsPage::Editor);
        s.apply(Command::SetSetting {
            id: "editor.tab_size",
            value: SettingValue::Int(2),
        });
        // Not applied until Apply / OK.
        assert_eq!(s.config.editor.tab_size, 4);
        assert_eq!(s.apply(Command::ApplySettings), vec![Command::SaveConfig]);
        assert_eq!(s.config.editor.tab_size, 2);
        assert_eq!(s.dialog, Some(WindowId::Settings));
        // Nothing changed: no save.
        assert!(s.apply(Command::ApplySettings).is_empty());
        // Cancel discards the draft.
        s.apply(Command::SetSetting {
            id: "editor.insert_spaces",
            value: SettingValue::Bool(false),
        });
        s.apply(Command::CloseWindow(WindowId::Settings));
        assert!(s.config.editor.insert_spaces);
        assert!(s.settings.draft.is_none());
        // OK applies and closes.
        s.apply(Command::ShowWindow(WindowId::Settings));
        s.apply(Command::SetSetting {
            id: "editor.insert_spaces",
            value: SettingValue::Bool(false),
        });
        assert_eq!(s.apply(Command::SettingsOk), vec![Command::SaveConfig]);
        assert!(!s.config.editor.insert_spaces);
        assert_eq!(s.dialog, None);
        // Tab now inserts the configured unit.
        s.open_tab(EditorTab::new("a.rs", None, TextBuffer::default()));
        s.apply(Command::Edit(EditorAction::Indent));
        assert_eq!(s.active_tab().unwrap().buffer.rope().to_string(), "\t");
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
