//! Daedalus Academy (`edition-academy` only; compiled with the `academy`
//! feature): the course catalog, the lesson beside the editor, Check, the
//! reference diff and Educator Studio.
//!
//! Nothing is read before the Academy is used: the catalog and the progress
//! store load on the first [`AcademyAction::Refresh`] (the Welcome screen or
//! the Academy window), and the Daedalus Learn v4 progress is imported then,
//! once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use daedalus_academy as ac;

use crate::command::WindowId;
use crate::run;
use crate::state::AppState;

/// Daedalus Learn v4 kept its folders under this name.
const LEARN_DIR: &str = "daedalus-learn";

/// Languages offered for a new course (the check command follows them).
pub const COURSE_LANGUAGES: &[&str] = &["Rust", "Python", "HTML", "JavaScript", "TypeScript", "Go"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcademyAction {
    /// Load (or reload) the catalog, progress and skill tree.
    Refresh,
    /// Open a course at a stage: its files go into the course's workspace.
    Start {
        course: String,
        stage: usize,
    },
    /// Continue where the learner stopped.
    Resume,
    /// Go to another stage of the open course.
    Stage(usize),
    /// Reveal the next hint.
    NextHint,
    /// Run the stage's verification.
    Check,
    /// Reference ↔ your file (the active editor).
    ReferenceDiff,
    SetImportPath(String),
    /// Install the `.dacademy` package at the import path.
    Import,
    // ---- Educator Studio ----
    /// File › New › Academy Course: show the form.
    NewCourseForm,
    SetNewTitle(String),
    SetNewLanguage(String),
    CreateCourse,
    SelectStudioStage(usize),
    SetStageTitle(String),
    AddStage,
    SetPlaceholderHint(String),
    /// Turn the selection in the active stage file into an answer placeholder.
    MarkPlaceholder,
    SetHiddenName(String),
    /// New hidden verification file for the selected stage.
    NewHidden,
    /// Write `<id>.dacademy` next to `course.toml`.
    Export,
}

/// A course folder being written (the open project has `course.toml`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StudioView {
    pub root: PathBuf,
    pub title: String,
    pub language: String,
    /// (id, title) of every stage.
    pub stages: Vec<(String, String)>,
    pub problem: Option<String>,
    pub selected: usize,
    pub stage_title: String,
    pub hint: String,
    pub hidden_name: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NewCourseForm {
    pub title: String,
    pub language: String,
}

/// The open lesson.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lesson {
    pub course: usize,
    pub stage: usize,
    pub workspace: PathBuf,
    /// Hints revealed so far.
    pub hints: usize,
    /// Result of the last Check of this stage.
    pub result: Option<bool>,
}

#[derive(Debug, Default)]
pub struct AcademyUi {
    pub loaded: bool,
    pub entries: Vec<ac::Entry>,
    /// Courses that failed to load.
    pub errors: Vec<String>,
    /// Course id → stages passed.
    pub done: BTreeMap<String, BTreeSet<String>>,
    pub mastery: Vec<ac::store::Mastery>,
    /// (course id, stage id) to resume.
    pub resume: Option<(String, String)>,
    pub lesson: Option<Lesson>,
    /// A Check is running in the Run console.
    pub checking: bool,
    pub import_path: String,
    /// What the Daedalus Learn import brought over (shown once).
    pub imported: Option<ac::store::Imported>,
    pub studio: Option<StudioView>,
    pub new_course: Option<NewCourseForm>,
    /// Where the Academy keeps its files; `None`: this edition's data folder
    /// (tests point it at a temporary folder).
    pub paths: Option<AcademyPaths>,
}

/// The Academy's folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcademyPaths {
    /// `academy.db`, `academy/courses`, `academy/workspaces`.
    pub data: PathBuf,
    /// Daedalus Learn v4's `memory.db` to import, if any.
    pub learn: Option<PathBuf>,
}

impl AcademyPaths {
    /// This edition's data folder and the user's Daedalus Learn database.
    pub fn current() -> Result<Self, String> {
        let data = crate::edition::Dirs::current()
            .map(|d| d.data)
            .ok_or_else(|| "No data folder (HOME is not set)".to_owned())?;
        let learn = crate::edition::Dirs::resolve(LEARN_DIR, &|k| std::env::var_os(k))
            .map(|d| d.data.join("memory.db"));
        Ok(Self { data, learn })
    }

    fn store(&self) -> Result<ac::store::Store, String> {
        ac::store::Store::open(&self.data.join("academy.db"))
    }

    fn installed(&self) -> PathBuf {
        self.data.join("academy").join("courses")
    }

    fn workspace(&self, course: &str) -> PathBuf {
        self.data.join("academy").join("workspaces").join(course)
    }
}

impl AcademyUi {
    pub fn course(&self, i: usize) -> Option<&ac::Course> {
        self.entries.get(i).map(|e| &e.course)
    }

    pub fn lesson_stage(&self) -> Option<(&ac::Course, &ac::Stage)> {
        let l = self.lesson.as_ref()?;
        let c = self.course(l.course)?;
        Some((c, c.stages.get(l.stage)?))
    }

    pub fn is_done(&self, course: &str, stage: &str) -> bool {
        self.done.get(course).is_some_and(|d| d.contains(stage))
    }

    /// Whether answer placeholders of `path` should be highlighted: a file of
    /// the open lesson's workspace, or a stage file of the course being written.
    pub fn highlights(&self, path: &Path) -> bool {
        self.lesson
            .as_ref()
            .is_some_and(|l| path.starts_with(&l.workspace))
            || self
                .studio
                .as_ref()
                .is_some_and(|s| path.starts_with(s.root.join("stages")))
    }
}

fn expand_home(path: &str) -> PathBuf {
    match path.strip_prefix("~/") {
        Some(rest) => std::env::var_os("HOME")
            .map_or_else(|| PathBuf::from(path), |h| PathBuf::from(h).join(rest)),
        None => PathBuf::from(path),
    }
}

impl AcademyUi {
    fn paths(&self) -> Result<AcademyPaths, String> {
        match &self.paths {
            Some(p) => Ok(p.clone()),
            None => AcademyPaths::current(),
        }
    }

    fn store(&self) -> Result<ac::store::Store, String> {
        self.paths()?.store()
    }
}

impl AppState {
    pub(crate) fn academy_action(&mut self, action: AcademyAction) {
        let result = match action {
            AcademyAction::Refresh => {
                self.academy_refresh();
                Ok(())
            }
            AcademyAction::Start { course, stage } => self.academy_start(&course, stage),
            AcademyAction::Resume => self.academy_resume(),
            AcademyAction::Stage(i) => match self.academy.lesson.as_ref() {
                Some(l) => {
                    let id = self.academy.entries[l.course].course.id.clone();
                    self.academy_start(&id, i)
                }
                None => Err("Open a course first".into()),
            },
            AcademyAction::NextHint => {
                if let Some((_, stage)) = self.academy.lesson_stage() {
                    let n = stage.hints.len();
                    if let Some(l) = &mut self.academy.lesson {
                        l.hints = (l.hints + 1).min(n);
                    }
                }
                Ok(())
            }
            AcademyAction::Check => self.academy_check(),
            AcademyAction::ReferenceDiff => self.academy_reference_diff(),
            AcademyAction::SetImportPath(p) => {
                self.academy.import_path = p;
                Ok(())
            }
            AcademyAction::Import => self.academy_import(),
            AcademyAction::NewCourseForm => {
                self.academy.new_course = Some(NewCourseForm {
                    title: String::new(),
                    language: COURSE_LANGUAGES[0].to_owned(),
                });
                self.show_window(WindowId::Academy);
                Ok(())
            }
            AcademyAction::SetNewTitle(t) => {
                if let Some(f) = &mut self.academy.new_course {
                    f.title = t;
                }
                Ok(())
            }
            AcademyAction::SetNewLanguage(l) => {
                if let Some(f) = &mut self.academy.new_course {
                    f.language = l;
                }
                Ok(())
            }
            AcademyAction::CreateCourse => self.academy_create_course(),
            AcademyAction::SelectStudioStage(i) => {
                if let Some(s) = &mut self.academy.studio {
                    s.selected = i.min(s.stages.len().saturating_sub(1));
                }
                Ok(())
            }
            AcademyAction::SetStageTitle(t) => {
                if let Some(s) = &mut self.academy.studio {
                    s.stage_title = t;
                }
                Ok(())
            }
            AcademyAction::AddStage => self.academy_add_stage(),
            AcademyAction::SetPlaceholderHint(h) => {
                if let Some(s) = &mut self.academy.studio {
                    s.hint = h;
                }
                Ok(())
            }
            AcademyAction::MarkPlaceholder => self.academy_mark_placeholder(),
            AcademyAction::SetHiddenName(n) => {
                if let Some(s) = &mut self.academy.studio {
                    s.hidden_name = n;
                }
                Ok(())
            }
            AcademyAction::NewHidden => self.academy_new_hidden(),
            AcademyAction::Export => self.academy_export(),
        };
        if let Err(e) = result {
            self.report(e, true);
        }
    }

    fn academy_refresh(&mut self) {
        let first = !self.academy.loaded;
        self.academy.loaded = true;
        let paths = self.academy.paths();
        let installed = paths
            .as_ref()
            .map(AcademyPaths::installed)
            .unwrap_or_default();
        let (entries, errors) = ac::catalog(&installed);
        self.academy.entries = entries;
        self.academy.errors = errors;
        match paths.and_then(|p| Ok((p.store()?, p.learn))) {
            Ok((store, learn)) => {
                if first && let Some(learn) = learn.filter(|l| l.is_file()) {
                    match store.import_learn(&learn) {
                        Ok(imported) if imported.ran => {
                            self.report(
                                format!(
                                    "Imported your Daedalus Learn progress: {} tasks, {} skills, {} checks",
                                    imported.tasks, imported.concepts, imported.attempts
                                ),
                                false,
                            );
                            self.academy.imported = Some(imported);
                        }
                        Ok(_) => {}
                        Err(e) => self.report(format!("Daedalus Learn import: {e}"), true),
                    }
                }
                self.academy.done = self
                    .academy
                    .entries
                    .iter()
                    .map(|e| {
                        let id = e.course.id.clone();
                        (id.clone(), store.done(&id).unwrap_or_default())
                    })
                    .collect();
                self.academy.mastery = store.mastery().unwrap_or_default();
                self.academy.resume = store.resume().unwrap_or_default();
            }
            Err(e) => self.report(e, true),
        }
        self.academy_project_changed();
    }

    /// After a project opened: a lesson workspace picks its stage up again,
    /// a course folder opens Educator Studio.
    pub(crate) fn academy_project_changed(&mut self) {
        let Some(root) = self.project.root.clone() else {
            self.academy.lesson = None;
            self.academy.studio = None;
            return;
        };
        self.academy.studio = root
            .join("course.toml")
            .is_file()
            .then(|| self.academy_studio_view(&root));
        if self
            .academy
            .lesson
            .as_ref()
            .is_some_and(|l| l.workspace == root)
        {
            return;
        }
        self.academy.lesson = None;
        if let Some((course, stage)) = ac::workspace::stage_of(&root)
            && let Some(ci) = self
                .academy
                .entries
                .iter()
                .position(|e| e.course.id == course)
            && let Some(si) = self.academy.entries[ci].course.stage_index(&stage)
        {
            self.academy.lesson = Some(Lesson {
                course: ci,
                stage: si,
                workspace: root,
                hints: 0,
                result: None,
            });
        }
    }

    fn academy_studio_view(&self, root: &Path) -> StudioView {
        let old = self.academy.studio.as_ref().filter(|s| s.root == root);
        let mut view = StudioView {
            root: root.to_path_buf(),
            selected: old.map_or(0, |s| s.selected),
            hint: old.map(|s| s.hint.clone()).unwrap_or_default(),
            ..StudioView::default()
        };
        match ac::course::read_dir(root, ac::package::MAX_BYTES).and_then(|f| ac::Course::parse(&f))
        {
            Ok(c) => {
                view.title = c.title;
                view.language = c.language;
                view.stages = c.stages.into_iter().map(|s| (s.id, s.title)).collect();
            }
            Err(e) => view.problem = Some(e),
        }
        view.selected = view.selected.min(view.stages.len().saturating_sub(1));
        view
    }

    fn academy_start(&mut self, course_id: &str, stage_index: usize) -> Result<(), String> {
        if !self.academy.loaded {
            self.academy_refresh();
        }
        let ci = self
            .academy
            .entries
            .iter()
            .position(|e| e.course.id == course_id)
            .ok_or_else(|| format!("No course {course_id}"))?;
        let course = self.academy.entries[ci].course.clone();
        let stage = course.stages.get(stage_index).ok_or("No such stage")?;
        if self.academy.checking {
            return Err("Wait for the running Check to finish".into());
        }
        let ws = self.academy.paths()?.workspace(&course.id);
        let written = ac::workspace::start(&ws, &course.id, stage)?;
        if let Ok(s) = self.academy.store() {
            let _ = s.opened(&course.id, &stage.id);
        }
        if self.project.root.as_deref() != Some(ws.as_path()) {
            self.open_project(&ws)
                .map_err(|e| format!("Cannot open {}: {e}", ws.display()))?;
        } else {
            // Same project: open tabs show the stage's new text, and the tree its new files.
            for path in &written {
                if let Ok(text) = std::fs::read_to_string(path) {
                    for tab in &mut self.editors {
                        if tab.path.as_deref() == Some(path.as_path()) {
                            tab.buffer.replace_all(&text);
                            tab.buffer.mark_saved();
                        }
                    }
                }
            }
            self.reload_tree_pub();
        }
        self.academy.lesson = Some(Lesson {
            course: ci,
            stage: stage_index,
            workspace: ws,
            hints: 0,
            result: None,
        });
        self.academy.resume = Some((course.id.clone(), stage.id.clone()));
        if let Some(first) = written.first() {
            self.open_file(first);
        }
        self.show_window(WindowId::Academy);
        Ok(())
    }

    fn academy_resume(&mut self) -> Result<(), String> {
        if !self.academy.loaded {
            self.academy_refresh();
        }
        let (course, stage) = self
            .academy
            .resume
            .clone()
            .ok_or("Nothing to resume yet: pick a course")?;
        let index = self
            .academy
            .entries
            .iter()
            .find(|e| e.course.id == course)
            .and_then(|e| e.course.stage_index(&stage))
            .ok_or_else(|| format!("Course {course} is no longer installed"))?;
        self.academy_start(&course, index)
    }

    fn academy_check(&mut self) -> Result<(), String> {
        let (course, stage) = self.academy.lesson_stage().ok_or("Open a lesson first")?;
        let (course_id, check, stage) = (course.id.clone(), stage.check.run.clone(), stage.clone());
        let ws = self
            .academy
            .lesson
            .as_ref()
            .map(|l| l.workspace.clone())
            .unwrap_or_default();
        if self.project.root.as_deref() != Some(ws.as_path()) {
            return Err(
                "Check runs in the lesson's project: open it again from the Academy".into(),
            );
        }
        if self.run.status == crate::state::RunStatus::Running {
            return Err("A process is running; stop it first (Ctrl+F2)".into());
        }
        if !self.save_all_pub() {
            return Ok(());
        }
        ac::workspace::install_hidden(&ws, &stage)?;
        let (program, args) = check
            .split_first()
            .ok_or("This stage has no check command")?;
        let launch = run::Launch {
            name: format!("Check: {}", stage.title),
            program: program.clone(),
            args: args.to_vec(),
            cwd: ws,
            env: Vec::new(),
            input: run::RunInput::Pipes,
        };
        self.academy.checking = true;
        if let Some(l) = &mut self.academy.lesson {
            l.result = None;
        }
        self.launch_adhoc(&format!("Check {course_id}/{}", stage.id), launch, true);
        if self.run.status != crate::state::RunStatus::Running {
            // It did not start (launch_adhoc reported why).
            self.academy_run_finished(false);
        }
        Ok(())
    }

    /// The Run console's process ended (or never started): finish a Check.
    pub(crate) fn academy_run_finished(&mut self, success: bool) {
        if !std::mem::take(&mut self.academy.checking) {
            return;
        }
        let Some((course, stage)) = self.academy.lesson_stage() else {
            return;
        };
        let (course_id, language, stage) =
            (course.id.clone(), course.language.clone(), stage.clone());
        if let Some(l) = &self.academy.lesson {
            ac::workspace::remove_hidden(&l.workspace, &stage);
        }
        let mistake = (!success).then_some("check failed");
        match self.academy.store() {
            Ok(s) => {
                if let Err(e) = s.record(
                    &course_id,
                    &stage.id,
                    &language,
                    &stage.concepts,
                    success,
                    mistake,
                ) {
                    self.report(e, true);
                }
                self.academy.mastery = s.mastery().unwrap_or_default();
            }
            Err(e) => self.report(e, true),
        }
        if success {
            self.academy
                .done
                .entry(course_id)
                .or_default()
                .insert(stage.id.clone());
        }
        if let Some(l) = &mut self.academy.lesson {
            l.result = Some(success);
        }
        self.report(
            if success {
                format!("✓ {} passed", stage.title)
            } else {
                format!(
                    "{}: not yet. Read the Run output, or reveal a hint",
                    stage.title
                )
            },
            !success,
        );
    }

    fn academy_reference_diff(&mut self) -> Result<(), String> {
        let (_, stage) = self.academy.lesson_stage().ok_or("Open a lesson first")?;
        let ws = self
            .academy
            .lesson
            .as_ref()
            .map(|l| l.workspace.clone())
            .unwrap_or_default();
        let tab = self.active_tab().ok_or("Open one of the lesson's files")?;
        let path = tab.path.clone().ok_or("Save the file first")?;
        let rel = path
            .strip_prefix(&ws)
            .map_err(|_| "This file is not part of the lesson".to_owned())?
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join("/");
        let reference = stage
            .reference(&rel)
            .ok_or_else(|| format!("No reference for {rel} in this stage"))?
            .to_owned();
        let mine = tab.buffer.rope().to_string();
        self.diff = Some(crate::git_ui::DiffView::build(
            path,
            format!("{rel}: reference ↔ yours"),
            Some(reference),
            mine,
        ));
        self.show_window(WindowId::Diff);
        Ok(())
    }

    fn academy_import(&mut self) -> Result<(), String> {
        let raw = self.academy.import_path.trim().to_owned();
        if raw.is_empty() {
            return Err("Enter the path of a .dacademy package".into());
        }
        let path = expand_home(&raw);
        let (course, files) = ac::package::read(&path)?;
        let dir = self.academy.paths()?.installed();
        std::fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        ac::package::install(&course, &files, &dir)?;
        self.academy.import_path.clear();
        self.academy_refresh();
        self.report(
            format!(
                "Installed course “{}” ({} stages)",
                course.title,
                course.stages.len()
            ),
            false,
        );
        Ok(())
    }

    fn academy_create_course(&mut self) -> Result<(), String> {
        let form = self.academy.new_course.clone().ok_or("No course form")?;
        if form.title.trim().is_empty() {
            return Err("Give the course a title".into());
        }
        let parent = self.default_project_parent();
        let dir = ac::studio::new_course(&parent, form.title.trim(), &form.language)?;
        self.academy.new_course = None;
        self.open_project(&dir)
            .map_err(|e| format!("Cannot open {}: {e}", dir.display()))?;
        self.academy_project_changed();
        self.open_file(&dir.join("course.toml"));
        self.show_window(WindowId::Academy);
        self.report(format!("Course created in {}", dir.display()), false);
        Ok(())
    }

    fn studio(&self) -> Result<&StudioView, String> {
        self.academy
            .studio
            .as_ref()
            .ok_or_else(|| "Open a course folder (with course.toml) to edit it".to_owned())
    }

    fn academy_add_stage(&mut self) -> Result<(), String> {
        let s = self.studio()?;
        let root = s.root.clone();
        let title = if s.stage_title.trim().is_empty() {
            format!("Stage {}", s.stages.len() + 1)
        } else {
            s.stage_title.trim().to_owned()
        };
        let id = ac::studio::add_stage(&root, &title)?;
        self.reload_tree_pub();
        self.academy.studio = Some(self.academy_studio_view(&root));
        if let Some(s) = &mut self.academy.studio {
            s.selected = s.stages.len().saturating_sub(1);
        }
        self.open_file(&root.join("stages").join(&id).join("theory.md"));
        Ok(())
    }

    fn academy_mark_placeholder(&mut self) -> Result<(), String> {
        let s = self.studio()?;
        let (root, hint) = (s.root.clone(), s.hint.clone());
        let tab = self
            .active_tab()
            .ok_or("Open a stage file and select the answer")?;
        let path = tab.path.clone().ok_or("Save the file first")?;
        let sel = tab
            .buffer
            .selection()
            .ok_or("Select the answer in the editor first")?;
        let rope = tab.buffer.rope();
        let (start, end) = (rope.char_to_byte(sel.start), rope.char_to_byte(sel.end));
        let text = rope.to_string();
        let new = ac::studio::mark_placeholder(&root, &path, &text, start, end, &hint)?;
        if let Some(tab) = self.active_tab_mut() {
            tab.buffer.replace_all(&new);
        }
        self.reload_tree_pub();
        self.report("Answer placeholder marked; the original is the stage's reference (solution/). Save the file.", false);
        Ok(())
    }

    fn academy_new_hidden(&mut self) -> Result<(), String> {
        let s = self.studio()?;
        let stage = s
            .stages
            .get(s.selected)
            .map(|(id, _)| id.clone())
            .ok_or("Add a stage first")?;
        let name = s.hidden_name.trim().to_owned();
        if name.is_empty() {
            return Err("Name the hidden test file (for example tests/check_stage.rs)".into());
        }
        let path = ac::studio::new_hidden(&s.root.clone(), &stage, &name)?;
        if let Some(s) = &mut self.academy.studio {
            s.hidden_name.clear();
        }
        self.reload_tree_pub();
        self.open_file(&path);
        Ok(())
    }

    fn academy_export(&mut self) -> Result<(), String> {
        let root = self.studio()?.root.clone();
        if !self.save_all_pub() {
            return Ok(());
        }
        let out = ac::studio::export(&root)?;
        self.reload_tree_pub();
        self.report(format!("Exported {}", out.display()), false);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highlights_only_lesson_and_stage_files() {
        let mut a = AcademyUi::default();
        assert!(!a.highlights(Path::new("/w/c/main.rs")));
        a.lesson = Some(Lesson {
            course: 0,
            stage: 0,
            workspace: "/w/c".into(),
            hints: 0,
            result: None,
        });
        assert!(a.highlights(Path::new("/w/c/src/main.rs")));
        assert!(!a.highlights(Path::new("/other/main.rs")));
        a.studio = Some(StudioView {
            root: "/course".into(),
            ..StudioView::default()
        });
        assert!(a.highlights(Path::new("/course/stages/s/files/a.py")));
        assert!(!a.highlights(Path::new("/course/course.toml")));
    }

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("academy-state-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn act(s: &mut AppState, a: AcademyAction) -> Vec<crate::Command> {
        s.apply(crate::Command::Academy(a))
    }

    /// Catalog → start a stage → hint → Check (pass) → reference diff → next
    /// stage, without touching the real data folder or Daedalus Learn.
    #[test]
    fn learner_flow() {
        let data = tmp("learner");
        let mut s = AppState::default();
        s.academy.paths = Some(AcademyPaths {
            data: data.clone(),
            learn: None,
        });
        act(&mut s, AcademyAction::Refresh);
        assert!(s.academy.entries.len() >= 3, "{:?}", s.academy.errors);

        act(
            &mut s,
            AcademyAction::Start {
                course: "python-first-steps".into(),
                stage: 0,
            },
        );
        let ws = data.join("academy/workspaces/python-first-steps");
        assert_eq!(s.project.root.as_deref(), Some(ws.as_path()));
        let l = s.academy.lesson.clone().expect("lesson open");
        assert_eq!((l.stage, l.hints), (0, 0));
        let open = s
            .active_tab()
            .and_then(|t| t.path.clone())
            .expect("a stage file is open");
        assert!(s.highlights_placeholders(&open));
        assert!(
            s.active_tab()
                .unwrap()
                .buffer
                .rope()
                .to_string()
                .contains("TODO")
        );

        act(&mut s, AcademyAction::NextHint);
        assert_eq!(s.academy.lesson.as_ref().unwrap().hints, 1);

        let fx = act(&mut s, AcademyAction::Check);
        assert!(s.academy.checking);
        assert!(
            fx.iter().any(|c| matches!(c, crate::Command::StartRun(_))),
            "{fx:?}"
        );
        let (_, stage) = s.academy.lesson_stage().unwrap();
        let hidden = ws.join(&stage.hidden[0].0);
        assert!(hidden.is_file(), "hidden test installed for Check");
        let stage_id = stage.id.clone();
        s.apply(crate::Command::RunFinished {
            code: Some(0),
            millis: 5,
            stopped: false,
        });
        assert!(!s.academy.checking && !hidden.exists());
        assert_eq!(s.academy.lesson.as_ref().unwrap().result, Some(true));
        assert!(s.academy.is_done("python-first-steps", &stage_id));
        assert_eq!(
            s.academy.resume,
            Some(("python-first-steps".into(), stage_id))
        );

        act(&mut s, AcademyAction::ReferenceDiff);
        assert!(s.diff.is_some());

        act(&mut s, AcademyAction::Stage(1));
        assert_eq!(s.academy.lesson.as_ref().unwrap().stage, 1);

        // Progress survives a restart.
        let mut again = AppState::default();
        again.academy.paths = Some(AcademyPaths {
            data: data.clone(),
            learn: None,
        });
        act(&mut again, AcademyAction::Refresh);
        assert_eq!(
            again
                .academy
                .done
                .get("python-first-steps")
                .map(BTreeSet::len),
            Some(1)
        );
        assert!(!again.academy.mastery.is_empty());
        let _ = std::fs::remove_dir_all(&data);
    }

    /// File › New › Academy Course → add a stage → export a package that
    /// installs back into the catalog.
    #[test]
    fn educator_flow() {
        let data = tmp("educator");
        let parent = tmp("educator-parent");
        let mut s = AppState::default();
        s.academy.paths = Some(AcademyPaths {
            data: data.clone(),
            learn: None,
        });
        s.config.touch_recent(&parent.join("anything"), "x", 1);
        act(&mut s, AcademyAction::NewCourseForm);
        act(&mut s, AcademyAction::SetNewTitle("Loops in Python".into()));
        act(&mut s, AcademyAction::SetNewLanguage("Python".into()));
        act(&mut s, AcademyAction::CreateCourse);
        let course = parent.join("loops-in-python");
        assert_eq!(s.project.root.as_deref(), Some(course.as_path()));
        assert_eq!(s.academy.studio.as_ref().map(|v| v.stages.len()), Some(1));

        act(&mut s, AcademyAction::SetStageTitle("While".into()));
        act(&mut s, AcademyAction::AddStage);
        let v = s.academy.studio.as_ref().unwrap();
        assert_eq!((v.stages.len(), v.selected), (2, 1));

        act(&mut s, AcademyAction::Export);
        let pkg = course.join("loops-in-python.dacademy");
        assert!(pkg.is_file());
        act(
            &mut s,
            AcademyAction::SetImportPath(pkg.display().to_string()),
        );
        act(&mut s, AcademyAction::Import);
        assert!(
            s.academy
                .entries
                .iter()
                .any(|e| e.course.id == "loops-in-python")
        );
        let _ = std::fs::remove_dir_all(&data);
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn home_expansion() {
        assert_eq!(expand_home("/a/b.dacademy"), PathBuf::from("/a/b.dacademy"));
    }
}
