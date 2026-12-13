//! Refactor menu: Rename (Shift+F6 in the editor), Extract Variable
//! (Ctrl+Alt+V), Extract Function (Ctrl+Alt+M), Move (F6), computed on the PSI by
//! `daedalus-psi-refactor` and shown as a diff preview before anything
//! changes. Applying: files that are not open are written first by the app
//! layer (`Command::WriteFileEdits`, all or none); only then are open tabs
//! edited (one undo step each), like Rename Symbol.
//!
//! Rename of a name that is not a parameter or local goes to the language
//! server when one other than the bundled `daedalus-ls` runs (it resolves
//! imports); else the PSI renames it in this file and, by spelling, in the
//! project's indexed files (marked heuristic in the preview).

use std::path::PathBuf;
use std::sync::Arc;

use daedalus_psi_core::{PsiFile, PsiKind, TextRange};
use daedalus_psi_refactor::{Project, RefactorPlan};

use crate::lsp;
use crate::state::AppState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefactorKind {
    Rename,
    ExtractVariable,
    ExtractFunction,
    /// A top-level item to another file (the dialog's field is the path).
    Move,
}

impl RefactorKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Rename => "Rename",
            Self::ExtractVariable => "Extract Variable",
            Self::ExtractFunction => "Extract Function",
            Self::Move => "Move",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefactorAction {
    /// Open the dialog for the caret / selection of the active editor.
    Start(RefactorKind),
    /// The name typed in the dialog.
    Input(String),
    /// Work out the plan and show its diff.
    Preview,
    /// Back from the preview to the name.
    Back,
    /// Apply the previewed plan.
    Apply,
    Cancel,
}

/// One line of a file's diff preview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewLine {
    /// `' '` context, `'-'` removed, `'+'` added, `'…'` skipped lines.
    pub mark: char,
    pub text: String,
}

/// The diff of one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreviewFile {
    pub label: String,
    pub places: usize,
    pub lines: Vec<PreviewLine>,
}

/// The refactoring dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefactorUi {
    pub kind: RefactorKind,
    /// What is being refactored (`count`, `1 + 2`).
    pub subject: String,
    pub name: String,
    pub path: Option<PathBuf>,
    /// Buffer version the dialog was opened for.
    pub version: u64,
    /// Byte range (selection) or caret (empty) in that text.
    pub range: TextRange,
    pub error: Option<String>,
    pub plan: Option<RefactorPlan>,
    pub preview: Vec<PreviewFile>,
}

/// A plan whose closed files are being written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingRefactor {
    pub plan: RefactorPlan,
    pub path: Option<PathBuf>,
    pub version: u64,
}

const CONTEXT: usize = 2;

/// A unified diff of `old` → `new`, two lines of context.
pub fn preview_lines(old: &str, new: &str) -> Vec<PreviewLine> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let mut rows: Vec<PreviewLine> = Vec::new();
    for op in crate::diff::diff_lines(&a, &b) {
        let (mark, text) = match op {
            crate::diff::Op::Equal { old, .. } => (' ', a[old]),
            crate::diff::Op::Delete { old } => ('-', a[old]),
            crate::diff::Op::Insert { new } => ('+', b[new]),
        };
        rows.push(PreviewLine {
            mark,
            text: text.to_owned(),
        });
    }
    let near = |i: usize| {
        let lo = i.saturating_sub(CONTEXT);
        let hi = (i + CONTEXT + 1).min(rows.len());
        rows[lo..hi].iter().any(|r| r.mark != ' ')
    };
    let mut out = Vec::new();
    let mut skipped = false;
    for (i, r) in rows.iter().enumerate() {
        if near(i) {
            if skipped && !out.is_empty() {
                out.push(PreviewLine {
                    mark: '…',
                    text: String::new(),
                });
            }
            skipped = false;
            out.push(r.clone());
        } else {
            skipped = true;
        }
    }
    out
}

/// Byte edits of `text` as spans (UTF-8 columns) for the app layer.
fn spans(path: &std::path::Path, text: &str, edits: &[(TextRange, String)]) -> lsp::FileEdit {
    let pos = |b: u32| {
        let b = b as usize;
        let line = text[..b].matches('\n').count();
        let ls = text[..b].rfind('\n').map_or(0, |i| i + 1);
        (line, b - ls)
    };
    lsp::FileEdit {
        path: path.to_path_buf(),
        edits: edits
            .iter()
            .map(|(r, t)| {
                let (line, col) = pos(r.start);
                let (end_line, end_col) = pos(r.end);
                (
                    lsp::Span {
                        path: path.to_path_buf(),
                        line,
                        col,
                        end_line,
                        end_col,
                        unit: lsp::ColumnUnit::Utf8,
                    },
                    t.clone(),
                )
            })
            .collect(),
    }
}

impl AppState {
    pub(crate) fn refactor_action(&mut self, action: RefactorAction) {
        match action {
            RefactorAction::Start(kind) => self.start_refactor(kind),
            RefactorAction::Input(v) => {
                if let Some(r) = &mut self.refactor {
                    r.name = v;
                    r.error = None;
                    r.plan = None;
                    r.preview.clear();
                }
            }
            RefactorAction::Preview => self.preview_refactor(),
            RefactorAction::Back => {
                if let Some(r) = &mut self.refactor {
                    r.plan = None;
                    r.preview.clear();
                }
            }
            RefactorAction::Apply => self.apply_refactor(),
            RefactorAction::Cancel => self.refactor = None,
        }
    }

    /// The active tab's PSI, built now if needed.
    fn refactor_psi(&mut self) -> Option<Arc<PsiFile>> {
        let tab = self.active_tab_mut()?;
        crate::psi_state::build_tab_psi(tab);
        tab.psi.fresh(tab.buffer.version()).cloned()
    }

    fn start_refactor(&mut self, kind: RefactorKind) {
        self.refactor = None;
        let Some(file) = self.refactor_psi() else {
            return;
        };
        let tab = self.active_tab().expect("psi implies a tab");
        let rope = tab.buffer.rope();
        let byte = |c: usize| rope.char_to_byte(c.min(rope.len_chars())) as u32;
        let caret = byte(tab.buffer.cursor());
        let sel = tab
            .buffer
            .selection()
            .filter(|r| !r.is_empty())
            .map(|r| TextRange::new(byte(r.start), byte(r.end)));
        let (path, version) = (tab.path.clone(), tab.buffer.version());
        let (subject, name, range) = match kind {
            RefactorKind::Rename => {
                let Some(ident) = file.identifier_at(caret) else {
                    self.report("Put the caret on a name to rename", true);
                    return;
                };
                let local = daedalus_psi_resolve::resolve_local(&file, ident)
                    .is_some_and(|t| file.kind(t) == PsiKind::Identifier);
                let server = self.servers.get(&tab.language.server_family()).filter(|i| {
                    matches!(i.phase, crate::state::ServerPhase::Running(_))
                        && i.name != crate::server_registry::BUILTIN_EXE
                        && !i.name.is_empty()
                });
                if !local && server.is_some() {
                    // The server resolves imports: its rename is exact.
                    self.insight_action(crate::InsightAction::RenameSymbol);
                    return;
                }
                let n = file.name(ident).unwrap_or_default().to_owned();
                (n.clone(), n, TextRange::empty(caret))
            }
            RefactorKind::Move => {
                let Some(root) = self.project.root.clone() else {
                    self.report("Move: open the project the file belongs to", true);
                    return;
                };
                let item = file
                    .ancestors_and_self(file.element_at(caret))
                    .find(|e| file.parent(*e) == Some(daedalus_psi_core::PsiElement::ROOT))
                    .and_then(|top| {
                        std::iter::once(top)
                            .chain(file.descendants(top))
                            .find_map(|d| {
                                let k = file.kind(d);
                                (k.is_type() || k.is_callable() || k == PsiKind::Variable)
                                    .then(|| file.name(d))
                                    .flatten()
                            })
                    });
                let Some(item) = item else {
                    self.report(
                        "Move: put the caret on a top-level function, class or type",
                        true,
                    );
                    return;
                };
                // Start from this file's folder.
                let dir = path
                    .as_ref()
                    .and_then(|p| p.parent())
                    .and_then(|d| d.strip_prefix(&root).ok())
                    .map(|d| d.display().to_string())
                    .unwrap_or_default();
                let to = if dir.is_empty() {
                    dir
                } else {
                    format!("{dir}/")
                };
                (item.to_owned(), to, TextRange::empty(caret))
            }
            RefactorKind::ExtractVariable | RefactorKind::ExtractFunction => {
                let Some(sel) = sel else {
                    self.report(
                        format!("{}: select the code to extract first", kind.title()),
                        true,
                    );
                    return;
                };
                let subject: String = file.slice(sel).trim().chars().take(60).collect();
                let name = if kind == RefactorKind::ExtractVariable {
                    "value"
                } else {
                    "extracted"
                };
                (subject, name.to_owned(), sel)
            }
        };
        self.completion = None;
        self.intentions = None;
        self.refactor = Some(RefactorUi {
            kind,
            subject,
            name,
            path,
            version,
            range,
            error: None,
            plan: None,
            preview: Vec::new(),
        });
    }

    fn plan_refactor(&mut self, r: &RefactorUi) -> Result<RefactorPlan, String> {
        let file = self.refactor_psi().ok_or("No editor")?;
        if file.version() != r.version || self.active_tab().and_then(|t| t.path.clone()) != r.path {
            return Err("The text changed: start the refactoring again".into());
        }
        let name = r.name.trim();
        match r.kind {
            RefactorKind::Rename => {
                let root = self.project.root.clone();
                let index = self
                    .psi_index
                    .as_ref()
                    .filter(|p| Some(&p.root) == root.as_ref())
                    .map(|p| p.index.clone());
                let this = match (&root, &r.path) {
                    (Some(root), Some(p)) => p.strip_prefix(root).ok().map(|p| p.to_path_buf()),
                    _ => None,
                };
                let open: Vec<(PathBuf, String)> = self
                    .editors
                    .iter()
                    .filter_map(|t| Some((t.path.clone()?, t.buffer.rope().to_string())))
                    .collect();
                let open_text =
                    |p: &std::path::Path| open.iter().find(|(q, _)| q == p).map(|(_, t)| t.clone());
                let project = match (&root, &index) {
                    (Some(root), Some(index)) => Some(Project {
                        root,
                        index,
                        this: this.as_deref(),
                        open_text: &open_text,
                    }),
                    _ => None,
                };
                daedalus_psi_refactor::rename(&file, r.range.start, name, project.as_ref())
            }
            RefactorKind::ExtractVariable => {
                daedalus_psi_refactor::extract_variable(&file, r.range, name)
            }
            RefactorKind::ExtractFunction => {
                daedalus_psi_refactor::extract_function(&file, r.range, name)
            }
            RefactorKind::Move => {
                let root = self.project.root.clone().ok_or("Open the project first")?;
                let this = r
                    .path
                    .as_ref()
                    .and_then(|p| p.strip_prefix(&root).ok())
                    .map(|p| p.to_path_buf())
                    .ok_or("Move works on a saved file of the open project")?;
                let ready = self
                    .psi_index
                    .as_ref()
                    .filter(|p| p.root == root)
                    .map(|p| p.index.clone());
                let index = ready
                    .clone()
                    .unwrap_or_else(|| Arc::new(daedalus_psi_index::StubIndex::new()));
                let open: Vec<(PathBuf, String)> = self
                    .editors
                    .iter()
                    .filter_map(|t| Some((t.path.clone()?, t.buffer.rope().to_string())))
                    .collect();
                let open_text =
                    |p: &std::path::Path| open.iter().find(|(q, _)| q == p).map(|(_, t)| t.clone());
                let project = Project {
                    root: &root,
                    index: &index,
                    this: Some(&this),
                    open_text: &open_text,
                };
                let mut plan = daedalus_psi_refactor::move_symbol(
                    &file,
                    r.range.start,
                    std::path::Path::new(name),
                    &project,
                )?;
                if ready.is_none() {
                    plan.notes.insert(
                        0,
                        "The project index is not ready: imports in other files are not updated"
                            .into(),
                    );
                }
                Ok(plan)
            }
        }
    }

    fn preview_refactor(&mut self) {
        let Some(r) = self.refactor.clone() else {
            return;
        };
        let result = self.plan_refactor(&r);
        let this = r
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .map_or("this file".to_owned(), |n| n.to_string_lossy().into_owned());
        let Some(ui) = &mut self.refactor else { return };
        match result {
            Ok(plan) => {
                ui.preview = plan
                    .changes
                    .iter()
                    .map(|c| PreviewFile {
                        label: c
                            .path
                            .as_ref()
                            .map_or(this.clone(), |p| p.display().to_string()),
                        places: c.edits.len(),
                        lines: preview_lines(
                            &c.text,
                            &daedalus_psi_refactor::apply(&c.text, &c.edits),
                        ),
                    })
                    .collect();
                ui.error = None;
                ui.plan = Some(plan);
            }
            Err(e) => {
                ui.error = Some(e);
                ui.plan = None;
                ui.preview.clear();
            }
        }
    }

    fn apply_refactor(&mut self) {
        let Some(r) = self.refactor.clone() else {
            return;
        };
        let Some(plan) = r.plan.clone() else {
            self.preview_refactor();
            return;
        };
        let current = self
            .active_tab()
            .map(|t| (t.path.clone(), t.buffer.version()));
        if current != Some((r.path.clone(), r.version)) {
            if let Some(ui) = &mut self.refactor {
                ui.error = Some("The text changed: start the refactoring again".into());
            }
            return;
        }
        self.refactor = None;
        let root = self.project.root.clone();
        let mut closed: Vec<lsp::FileEdit> = Vec::new();
        for c in &plan.changes {
            let Some(rel) = &c.path else { continue };
            let abs = root.as_ref().map_or(rel.clone(), |r| r.join(rel));
            if !self.editors.iter().any(|t| t.path.as_ref() == Some(&abs)) {
                closed.push(spans(&abs, &c.text, &c.edits));
            }
        }
        let pending = PendingRefactor {
            plan,
            path: r.path,
            version: r.version,
        };
        if closed.is_empty() {
            self.finish_refactor(pending);
        } else {
            let what = pending.plan.title.clone();
            for f in &closed {
                if let Err(e) = self.history.before_refactor(&f.path, &what) {
                    self.report(e, true);
                }
            }
            self.refactor_pending = Some(pending);
            self.effects.push(crate::Command::WriteFileEdits(closed));
        }
    }

    /// The app layer wrote (or refused) a refactoring's closed files.
    pub(crate) fn refactor_written(&mut self, result: Result<usize, String>) {
        let Some(p) = self.refactor_pending.take() else {
            return;
        };
        match result {
            Ok(_) => self.finish_refactor(p),
            Err(e) => self.report(
                format!("{} not applied, no file was changed: {e}", p.plan.title),
                true,
            ),
        }
    }

    /// Edit the open tabs of a plan (one undo step each); with other files
    /// involved, save them so disk and tabs agree.
    fn finish_refactor(&mut self, p: PendingRefactor) {
        let root = self.project.root.clone();
        let many = p.plan.changes.len() > 1;
        let mut unsaved = Vec::new();
        for c in &p.plan.changes {
            let found = match (&c.path, &p.path) {
                (None, Some(path)) => self
                    .editors
                    .iter()
                    .position(|t| t.path.as_ref() == Some(path)),
                (None, None) => self.active_editor,
                (Some(rel), _) => {
                    let abs = root.as_ref().map_or(rel.clone(), |r| r.join(rel));
                    self.editors
                        .iter()
                        .position(|t| t.path.as_ref() == Some(&abs))
                }
            };
            // A closed file: written by the app layer.
            let Some(i) = found else { continue };
            let tab = &mut self.editors[i];
            // Edits were computed for this text.
            if *tab.buffer.rope() != c.text.as_str() {
                unsaved.push(tab.title.clone());
                continue;
            }
            let rope = tab.buffer.rope();
            let edits = c
                .edits
                .iter()
                .map(|(r, t)| {
                    (
                        rope.byte_to_char(r.start as usize)..rope.byte_to_char(r.end as usize),
                        t.clone(),
                    )
                })
                .collect();
            tab.buffer.replace_ranges(edits);
            if c.path.is_none()
                && let Some(s) = p.plan.select
            {
                let rope = tab.buffer.rope();
                let (a, z) = (
                    rope.byte_to_char(s.start as usize),
                    rope.byte_to_char(s.end as usize),
                );
                tab.buffer.set_cursor(a, false);
                tab.buffer.set_cursor(z, true);
            }
            tab.sync_syntax();
            if many && !self.save_tab(i) {
                unsaved.push(self.editors[i].title.clone());
            }
        }
        let n = p.plan.places();
        let files = p.plan.changes.len();
        let mut msg = format!(
            "{}: {n} change{} in {files} file{}",
            p.plan.title,
            if n == 1 { "" } else { "s" },
            if files == 1 { "" } else { "s" }
        );
        if !unsaved.is_empty() {
            msg.push_str(&format!("; not applied or saved: {}", unsaved.join(", ")));
        }
        self.report(msg, !unsaved.is_empty());
    }
}

/// For tests: the changes of a plan by label.
#[cfg(test)]
fn labels(changes: &[daedalus_psi_refactor::FileChange]) -> Vec<Option<PathBuf>> {
    changes.iter().map(|c| c.path.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppState, Command, EditorAction, TextBuffer};

    fn open(s: &mut AppState, path: std::path::PathBuf, text: &str, sel: std::ops::Range<usize>) {
        let mut t = crate::state::EditorTab::new(
            path.file_name().unwrap().to_string_lossy().into_owned(),
            Some(path),
            TextBuffer::from_text(text),
        );
        t.buffer.set_cursor(sel.start, false);
        if sel.end > sel.start {
            t.buffer.set_cursor(sel.end, true);
        }
        s.editors.push(t);
        s.active_editor = Some(s.editors.len() - 1);
    }

    fn text(s: &AppState) -> String {
        s.active_tab().unwrap().buffer.rope().to_string()
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-rust"),
        ignore = "needs grammars not in this edition: rust"
    )]
    fn extract_variable_preview_apply_undo() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        let src = "fn f() {\n    g(1 + 2);\n}\n";
        let a = src.find("1 + 2").unwrap();
        open(
            &mut s,
            std::env::temp_dir().join("dd-refactor-ev.rs"),
            src,
            a..a + 5,
        );
        s.apply(Command::Refactor(RefactorAction::Start(
            RefactorKind::ExtractVariable,
        )));
        assert_eq!(s.refactor.as_ref().unwrap().subject, "1 + 2");
        s.apply(Command::Refactor(RefactorAction::Input("sum".into())));
        s.apply(Command::Refactor(RefactorAction::Preview));
        let ui = s.refactor.clone().unwrap();
        assert!(ui.error.is_none(), "{:?}", ui.error);
        assert_eq!(ui.preview.len(), 1);
        let marks: Vec<char> = ui.preview[0].lines.iter().map(|l| l.mark).collect();
        assert!(marks.contains(&'+') && marks.contains(&'-'));
        s.apply(Command::Refactor(RefactorAction::Apply));
        assert!(s.refactor.is_none());
        assert_eq!(text(&s), "fn f() {\n    let sum = 1 + 2;\n    g(sum);\n}\n");
        assert_eq!(
            s.active_tab().unwrap().buffer.selected_text().as_deref(),
            Some("sum")
        );
        s.apply(Command::Edit(EditorAction::Undo));
        assert_eq!(text(&s), src, "one undo step");
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-python"),
        ignore = "needs grammars not in this edition: python"
    )]
    fn rename_across_closed_files_waits_for_the_write() {
        let _langs = crate::edition::all_languages();
        let root = std::env::temp_dir().join(format!("dd-refactor-state-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let lib = "def carve(seed):\n    return seed\n";
        std::fs::write(root.join("lib.py"), lib).unwrap();
        std::fs::write(root.join("main.py"), "from lib import carve\ncarve(1)\n").unwrap();
        let mut idx = daedalus_psi_index::StubIndex::new();
        let files = ["lib.py", "main.py"].map(PathBuf::from);
        idx.refresh(
            &root,
            files.iter().map(PathBuf::as_path),
            &Default::default(),
        );
        let mut s = AppState::default();
        s.project.root = Some(root.clone());
        s.psi_index = Some(crate::psi_search::PsiIndexState {
            root: root.clone(),
            index: Arc::new(idx),
        });
        open(&mut s, root.join("lib.py"), lib, 5..5);
        s.apply(Command::Refactor(RefactorAction::Start(
            RefactorKind::Rename,
        )));
        s.apply(Command::Refactor(RefactorAction::Input("cut".into())));
        s.apply(Command::Refactor(RefactorAction::Preview));
        let plan = s.refactor.as_ref().unwrap().plan.clone().expect("plan");
        assert!(plan.heuristic);
        assert_eq!(
            labels(&plan.changes),
            [None, Some(PathBuf::from("main.py"))]
        );
        let fx = s.apply(Command::Refactor(RefactorAction::Apply));
        assert!(
            matches!(&fx[..], [Command::WriteFileEdits(f)] if f.len() == 1 && f[0].edits.len() == 2)
        );
        assert_eq!(text(&s), lib, "the tab waits for the write");
        s.apply(Command::FileEditsWritten(Ok(1)));
        assert_eq!(text(&s), "def cut(seed):\n    return seed\n");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-python"),
        ignore = "needs grammars not in this edition: python"
    )]
    fn move_writes_closed_files_then_edits_the_tab() {
        let _langs = crate::edition::all_languages();
        let root = std::env::temp_dir().join(format!("dd-refactor-move-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let util = "def carve(n):\n    return n\n\n\ndef keep():\n    return 0\n";
        std::fs::write(root.join("util.py"), util).unwrap();
        std::fs::write(root.join("walls.py"), "WIDTH = 3\n").unwrap();
        std::fs::write(root.join("main.py"), "from util import carve\ncarve(1)\n").unwrap();
        let mut idx = daedalus_psi_index::StubIndex::new();
        let files = ["util.py", "walls.py", "main.py"].map(PathBuf::from);
        idx.refresh(
            &root,
            files.iter().map(PathBuf::as_path),
            &Default::default(),
        );
        let mut s = AppState::default();
        s.project.root = Some(root.clone());
        s.psi_index = Some(crate::psi_search::PsiIndexState {
            root: root.clone(),
            index: Arc::new(idx),
        });
        open(&mut s, root.join("util.py"), util, 5..5);
        s.apply(Command::Refactor(RefactorAction::Start(RefactorKind::Move)));
        let ui = s.refactor.clone().expect("dialog");
        assert_eq!(ui.subject, "carve");
        s.apply(Command::Refactor(RefactorAction::Input("walls.py".into())));
        s.apply(Command::Refactor(RefactorAction::Preview));
        let ui = s.refactor.clone().unwrap();
        assert!(ui.error.is_none(), "{:?}", ui.error);
        assert_eq!(ui.preview.len(), 3, "util, walls, main");
        let fx = s.apply(Command::Refactor(RefactorAction::Apply));
        assert!(matches!(&fx[..], [Command::WriteFileEdits(f)] if f.len() == 2));
        assert_eq!(text(&s), util, "the tab waits for the write");
        s.apply(Command::FileEditsWritten(Ok(2)));
        assert_eq!(text(&s), "def keep():\n    return 0\n");
        // Saved too, so disk and tab agree.
        assert_eq!(
            std::fs::read_to_string(root.join("util.py")).unwrap(),
            "def keep():\n    return 0\n"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn preview_has_context_and_gaps() {
        let old = "a\nb\nc\nd\ne\nf\ng\nh\n";
        let new = "A\nb\nc\nd\ne\nf\ng\nH\n";
        let marks: String = preview_lines(old, new).iter().map(|l| l.mark).collect();
        assert_eq!(marks, "-+  …  -+");
    }
}
