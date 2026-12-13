//! Daedalus Academy (`edition-academy` only; compiled with the `academy`
//! feature): the tutorial library. The Welcome screen is the library (home
//! shelves, then a tutorial's chapters); the Academy tool window shows the
//! open chapter beside the editor. **Try it** writes an example into the
//! tutorial's playground project and runs it in the Run console.
//!
//! Nothing is read before the library is used: the catalog and the progress
//! store load on the first [`AcademyAction::Refresh`], and the Daedalus
//! Learn v4 progress is imported then, once.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use daedalus_academy as ac;
use daedalus_academy::library::{self, Piece, Runner};

use crate::command::WindowId;
use crate::run;
use crate::state::{AppState, ConsoleKind, ConsoleLine, Queued, RunStatus};
use crate::syntax::Highlight;

/// Daedalus Learn v4 kept its folders under this name.
const LEARN_DIR: &str = "daedalus-learn";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AcademyAction {
    /// Load (or reload) the catalog and progress.
    Refresh,
    /// Back to the library home (the shelves).
    Home,
    /// Open a tutorial at a chapter (`None`: where the reader stopped, or
    /// the first chapter).
    Open {
        tutorial: String,
        chapter: Option<String>,
    },
    /// Another chapter of the open tutorial.
    Chapter(usize),
    Next,
    Prev,
    /// Open the chapter read last.
    Continue,
    /// The home's search box.
    Search(String),
    /// The home's shelf filter (`None`: every shelf).
    Category(Option<String>),
    /// Choose an option of a quiz question of the open chapter.
    Answer {
        question: usize,
        choice: usize,
    },
    /// Run example `n` of the open chapter.
    TryIt(usize),
    /// Show the library (the Welcome screen).
    ShowLibrary,
}

/// The chapter being read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reading {
    pub tutorial: usize,
    pub chapter: usize,
    pub pieces: Vec<Piece>,
    /// Syntax classes of each code piece (one per byte of each line), by
    /// piece index; empty for other pieces and unknown languages.
    pub highlights: Vec<Vec<Vec<Highlight>>>,
    /// Question → the option chosen.
    pub answers: BTreeMap<usize, usize>,
}

#[derive(Debug, Default)]
pub struct AcademyUi {
    pub loaded: bool,
    pub tutorials: Vec<library::Tutorial>,
    /// Why the catalog did not load.
    pub error: Option<String>,
    /// Tutorial id → chapters read.
    pub done: BTreeMap<String, BTreeSet<String>>,
    /// (tutorial id, chapter id) read last.
    pub resume: Option<(String, String)>,
    pub reading: Option<Reading>,
    pub search: String,
    pub category: Option<String>,
    /// What the Daedalus Learn import brought over (shown once).
    pub imported: Option<ac::store::Imported>,
    /// Where the Academy keeps its files, set by the app shell
    /// ([`AppState::enable_academy`]); `None` (tests, by default): progress
    /// is not kept and Try it is off.
    pub paths: Option<AcademyPaths>,
}

/// The Academy's folders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AcademyPaths {
    /// `academy.db` and `academy/playground`.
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

    /// The project Try-it writes a tutorial's examples into.
    pub fn playground(&self, tutorial: &str) -> PathBuf {
        self.data.join("academy").join("playground").join(tutorial)
    }
}

impl AcademyUi {
    pub fn tutorial(&self, id: &str) -> Option<(usize, &library::Tutorial)> {
        self.tutorials.iter().enumerate().find(|(_, t)| t.id == id)
    }

    /// The open tutorial and chapter.
    pub fn open(&self) -> Option<(&library::Tutorial, &library::ChapterMeta)> {
        let r = self.reading.as_ref()?;
        let t = self.tutorials.get(r.tutorial)?;
        Some((t, t.chapters.get(r.chapter)?))
    }

    pub fn is_done(&self, tutorial: &str, chapter: &str) -> bool {
        self.done.get(tutorial).is_some_and(|d| d.contains(chapter))
    }

    /// Chapters of `tutorial` read so far.
    pub fn read_count(&self, tutorial: &library::Tutorial) -> usize {
        self.done.get(&tutorial.id).map_or(0, |d| {
            tutorial
                .chapters
                .iter()
                .filter(|c| d.contains(&c.id))
                .count()
        })
    }

    /// Tutorials on the home, after the search and the shelf filter. A
    /// search also matches chapter titles: (tutorial index, matching
    /// chapter indices).
    pub fn shelf(&self) -> Vec<(usize, Vec<usize>)> {
        let q = self.search.trim().to_lowercase();
        self.tutorials
            .iter()
            .enumerate()
            .filter(|(_, t)| self.category.as_ref().is_none_or(|c| *c == t.category))
            .filter_map(|(i, t)| {
                if q.is_empty() {
                    return Some((i, Vec::new()));
                }
                let chapters: Vec<usize> = t
                    .chapters
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.title.to_lowercase().contains(&q))
                    .map(|(j, _)| j)
                    .collect();
                let hit = t.title.to_lowercase().contains(&q)
                    || t.language.to_lowercase().contains(&q)
                    || t.summary.to_lowercase().contains(&q);
                (hit || !chapters.is_empty()).then_some((i, chapters))
            })
            .collect()
    }

    fn paths(&self) -> Result<AcademyPaths, String> {
        self.paths
            .clone()
            .ok_or_else(|| "The Academy has no data folder in this window".to_owned())
    }

    fn store(&self) -> Result<ac::store::Store, String> {
        self.paths()?.store()
    }
}

impl AppState {
    /// Keep Academy progress and playgrounds in this edition's data folder
    /// (the app shell calls this at start-up; nothing is read until the
    /// library is opened).
    pub fn enable_academy(&mut self, paths: AcademyPaths) {
        self.academy.paths = Some(paths);
    }

    pub(crate) fn academy_action(&mut self, action: AcademyAction) {
        if !self.academy.loaded && action != AcademyAction::Refresh {
            self.academy_refresh();
        }
        let result = match action {
            AcademyAction::Refresh => {
                self.academy_refresh();
                Ok(())
            }
            AcademyAction::Home => {
                self.academy.reading = None;
                self.show_window(WindowId::Welcome);
                Ok(())
            }
            AcademyAction::Open { tutorial, chapter } => {
                self.academy_open(&tutorial, chapter.as_deref())
            }
            AcademyAction::Chapter(i) => self.academy_chapter(i),
            AcademyAction::Next => match &self.academy.reading {
                Some(r) => self.academy_chapter(r.chapter + 1),
                None => Ok(()),
            },
            AcademyAction::Prev => match &self.academy.reading {
                Some(r) if r.chapter > 0 => self.academy_chapter(r.chapter - 1),
                _ => Ok(()),
            },
            AcademyAction::Continue => match self.academy.resume.clone() {
                Some((t, c)) => self.academy_open(&t, Some(&c)),
                None => Err("Nothing to continue yet: pick a tutorial".into()),
            },
            AcademyAction::Search(q) => {
                self.academy.search = q;
                Ok(())
            }
            AcademyAction::Category(c) => {
                self.academy.category = c;
                Ok(())
            }
            AcademyAction::Answer { question, choice } => {
                if let Some(r) = &mut self.academy.reading {
                    r.answers.entry(question).or_insert(choice);
                }
                Ok(())
            }
            AcademyAction::TryIt(n) => self.academy_try_it(n),
            AcademyAction::ShowLibrary => {
                self.show_window(WindowId::Welcome);
                Ok(())
            }
        };
        if let Err(e) = result {
            self.report(e, true);
        }
    }

    fn academy_refresh(&mut self) {
        let first = !self.academy.loaded;
        self.academy.loaded = true;
        match library::catalog() {
            Ok(t) => {
                self.academy.tutorials = t;
                self.academy.error = None;
            }
            Err(e) => self.academy.error = Some(e),
        }
        let Some(paths) = self.academy.paths.clone() else {
            return;
        };
        match paths.store().map(|s| (s, paths.learn)) {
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
                    .tutorials
                    .iter()
                    .map(|t| (t.id.clone(), store.done(&t.id).unwrap_or_default()))
                    .collect();
                // Resume only into a chapter that still exists.
                self.academy.resume = store.resume().unwrap_or_default().filter(|(t, c)| {
                    self.academy
                        .tutorial(t)
                        .is_some_and(|(_, t)| t.chapter_index(c).is_some())
                });
            }
            Err(e) => self.report(e, true),
        }
    }

    fn academy_open(&mut self, tutorial: &str, chapter: Option<&str>) -> Result<(), String> {
        let (ti, t) = self
            .academy
            .tutorial(tutorial)
            .ok_or_else(|| format!("No tutorial {tutorial}"))?;
        let ci = match chapter {
            Some(c) => t
                .chapter_index(c)
                .ok_or_else(|| format!("{}: no chapter {c}", t.title))?,
            // Where the reader stopped in this tutorial, or the start.
            None => self
                .academy
                .resume
                .as_ref()
                .filter(|(rt, _)| rt == tutorial)
                .and_then(|(_, c)| t.chapter_index(c))
                .unwrap_or(0),
        };
        self.academy.reading = Some(Reading {
            tutorial: ti,
            chapter: 0,
            pieces: Vec::new(),
            highlights: Vec::new(),
            answers: BTreeMap::new(),
        });
        self.academy_chapter(ci)
    }

    fn academy_chapter(&mut self, ci: usize) -> Result<(), String> {
        let Some(r) = &self.academy.reading else {
            return Err("Open a tutorial first".into());
        };
        let t = &self.academy.tutorials[r.tutorial];
        let Some(c) = t.chapters.get(ci) else {
            return Ok(());
        };
        let src = library::chapter_source(&t.id, &c.id)
            .ok_or_else(|| format!("{}: chapter {} is missing", t.title, c.id))?;
        let pieces = library::parse_chapter(src).map_err(|e| format!("{}: {e}", c.title))?;
        let (tid, cid) = (t.id.clone(), c.id.clone());
        let r = self.academy.reading.as_mut().expect("checked above");
        r.chapter = ci;
        r.highlights = pieces.iter().map(highlight_piece).collect();
        r.pieces = pieces;
        r.answers.clear();
        if let Ok(store) = self.academy.store() {
            let _ = store.opened(&tid, &cid);
            let _ = store.complete(&tid, &cid);
        }
        self.academy
            .done
            .entry(tid.clone())
            .or_default()
            .insert(cid.clone());
        self.academy.resume = Some((tid, cid));
        Ok(())
    }

    /// The open chapter's example `n`.
    fn academy_example(&self, n: usize) -> Option<(&library::Tutorial, &str, &ac::Example)> {
        let r = self.academy.reading.as_ref()?;
        let t = self.academy.tutorials.get(r.tutorial)?;
        let c = t.chapters.get(r.chapter)?;
        r.pieces.iter().find_map(|p| match p {
            Piece::Example(i, e) if *i == n => Some((t, c.id.as_str(), e)),
            _ => None,
        })
    }

    fn academy_try_it(&mut self, n: usize) -> Result<(), String> {
        let (t, chapter, e) = self.academy_example(n).ok_or("No such example")?;
        let (tid, title, chapter, e) =
            (t.id.clone(), t.title.clone(), chapter.to_owned(), e.clone());
        let runner =
            library::runner(&e.lang).ok_or_else(|| format!("{} examples do not run", e.lang))?;
        if matches!(runner, Runner::Process { .. } | Runner::Sql)
            && self.run.status == RunStatus::Running
        {
            return Err("A process is running; stop it first (Ctrl+F2)".into());
        }
        let root = self.academy.paths()?.playground(&tid);
        let dir = root.join(format!("{chapter}-{}", n + 1));
        let file_name = match &runner {
            Runner::Process { file, .. } => *file,
            Runner::Sql => "main.sql",
            Runner::Page => "index.html",
        };
        let file = dir.join(file_name);
        let text = match runner {
            Runner::Page => library::page_document(&e.code),
            _ => e.code.clone(),
        };
        // An example the reader changed keeps the change: Try it runs their
        // version (delete the file to get the original back).
        let edited = std::fs::read_to_string(&file).is_ok_and(|old| old != text);
        if !edited {
            std::fs::create_dir_all(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
            std::fs::write(&file, &text).map_err(|err| format!("{}: {err}", file.display()))?;
        }
        if self.project.root.as_deref() != Some(root.as_path()) {
            if self.has_unsaved() {
                return Err(
                    "Save or close modified tabs before Try it opens the playground".into(),
                );
            }
            self.open_project(&root)
                .map_err(|err| format!("Cannot open {}: {err}", root.display()))?;
        } else {
            self.welcome = false;
            self.reload_tree_pub();
        }
        self.open_file(&file);
        if !self.save_all_pub() {
            return Ok(());
        }
        self.show_window(WindowId::Academy);
        if edited {
            self.report(
                "Running your edited copy of this example (delete the file to get the original)",
                false,
            );
        }
        let code = std::fs::read_to_string(&file).unwrap_or(text);
        let name = format!("{title}: {chapter} #{}", n + 1);
        match runner {
            Runner::Page => {
                self.effects.push(crate::Command::OpenExternally(file));
            }
            Runner::Sql => self.academy_run_sql(&name, &code),
            Runner::Process { file: f, steps } => {
                let exe = dir.join(library::exe_name());
                let queued = steps
                    .iter()
                    .map(|step| {
                        let words: Vec<String> = step
                            .iter()
                            .map(|w| {
                                w.replace("{file}", f)
                                    .replace("{exe}", &exe.to_string_lossy())
                            })
                            .collect();
                        Queued::Launch {
                            name: name.clone(),
                            launch: run::Launch {
                                name: name.clone(),
                                program: words[0].clone(),
                                args: words[1..].to_vec(),
                                cwd: dir.clone(),
                                env: Vec::new(),
                                input: run::RunInput::Pipes,
                            },
                            show_run: true,
                        }
                    })
                    .collect();
                self.run_queue(queued);
            }
        }
        Ok(())
    }

    /// SQL examples run in-process (bundled SQLite), printed to the Run
    /// console like a finished process.
    fn academy_run_sql(&mut self, name: &str, sql: &str) {
        let started = std::time::Instant::now();
        self.run.queue.clear();
        self.run.console.clear();
        self.run.config_name = name.to_owned();
        self.run.push_line(ConsoleLine::new(
            ConsoleKind::Dim,
            "$ SQLite (in-memory database)",
        ));
        let result = library::run_sql(sql);
        let success = result.is_ok();
        let (kind, text) = match result {
            Ok(out) if out.is_empty() => (ConsoleKind::Dim, "(no rows returned)".to_owned()),
            Ok(out) => (ConsoleKind::Normal, out),
            Err(e) => (ConsoleKind::Error, format!("Error: {e}")),
        };
        for line in text.lines() {
            self.run.push_line(ConsoleLine::new(kind, line));
        }
        self.run.status = RunStatus::Finished {
            secs: started.elapsed().as_secs_f32(),
            success,
        };
        self.layout.bottom = Some(WindowId::Run);
    }
}

/// File extension for a code fence's language.
fn extension(lang: &str) -> Option<&'static str> {
    Some(match lang {
        "python" | "py" => "py",
        "rust" | "rs" => "rs",
        "javascript" | "js" => "js",
        "go" => "go",
        "java" => "java",
        "c" => "c",
        "cpp" | "c++" => "cpp",
        "csharp" | "cs" => "cs",
        "kotlin" | "kt" => "kt",
        "php" => "php",
        "typescript" | "ts" => "ts",
        "regex" => "txt",
        "sql" => "sql",
        "html" => "html",
        "css" => "css",
        "bash" | "sh" | "shell" => "sh",
        "toml" => "toml",
        "json" => "json",
        _ => return None,
    })
}

/// Colour a code piece the way the editor would.
fn highlight_piece(p: &Piece) -> Vec<Vec<Highlight>> {
    let (lang, code) = match p {
        Piece::Example(_, e) => (e.lang.as_str(), e.code.as_str()),
        Piece::Text(ac::markdown::Block::Code { lang, text }) => {
            (lang.split_whitespace().next().unwrap_or(""), text.as_str())
        }
        _ => return Vec::new(),
    };
    let Some(ext) = extension(&lang.to_ascii_lowercase()) else {
        return Vec::new();
    };
    let tab = crate::state::EditorTab::new(
        format!("example.{ext}"),
        None,
        crate::TextBuffer::from_text(code),
    );
    let n = tab.buffer.rope().len_lines();
    if let Some(s) = &tab.syntax {
        s.highlight_lines(&tab.buffer, 0..n)
    } else if let Some(l) = &tab.lexer {
        l.highlight_lines(&tab.buffer, 0..n)
    } else {
        Vec::new()
    }
}

/// Whether `path` is inside an Academy playground (for tests and the UI).
pub fn in_playground(paths: &AcademyPaths, path: &Path) -> bool {
    path.starts_with(paths.data.join("academy").join("playground"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Command;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("academy-state-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn act(s: &mut AppState, a: AcademyAction) -> Vec<Command> {
        s.apply(Command::Academy(a))
    }

    fn reader(tag: &str) -> (AppState, PathBuf) {
        let data = tmp(tag);
        let mut s = AppState::default();
        s.academy.paths = Some(AcademyPaths {
            data: data.clone(),
            learn: None,
        });
        act(&mut s, AcademyAction::Refresh);
        assert!(s.academy.error.is_none(), "{:?}", s.academy.error);
        (s, data)
    }

    /// Home → open → next/prev → progress and Continue survive a reload,
    /// without touching the real data folder or Daedalus Learn.
    #[test]
    fn reading_flow() {
        let (mut s, data) = reader("reading");
        assert!(s.academy.tutorial("python").is_some());
        act(
            &mut s,
            AcademyAction::Open {
                tutorial: "python".into(),
                chapter: None,
            },
        );
        let (t, c) = s.academy.open().expect("a chapter is open");
        assert_eq!(
            (t.id.as_str(), c.id.as_str()),
            ("python", t.chapters[0].id.as_str())
        );
        act(&mut s, AcademyAction::Next);
        act(&mut s, AcademyAction::Next);
        act(&mut s, AcademyAction::Prev);
        let second = s.academy.open().unwrap().1.id.clone();
        assert_eq!(s.academy.reading.as_ref().unwrap().chapter, 1);
        assert_eq!(s.academy.read_count(&s.academy.tutorials[0].clone()), 3);

        // A fresh window: progress and Continue come back from the store.
        let mut s2 = AppState::default();
        s2.academy.paths = s.academy.paths.clone();
        act(&mut s2, AcademyAction::Refresh);
        assert_eq!(s2.academy.resume, Some(("python".into(), second.clone())));
        act(&mut s2, AcademyAction::Continue);
        assert_eq!(s2.academy.open().unwrap().1.id, second);
        act(&mut s2, AcademyAction::Home);
        assert!(s2.academy.reading.is_none());
        let _ = std::fs::remove_dir_all(&data);
    }

    #[test]
    fn search_and_shelves() {
        let (mut s, data) = reader("search");
        let all = s.academy.shelf().len();
        assert_eq!(all, s.academy.tutorials.len());
        act(&mut s, AcademyAction::Search("variables".into()));
        let hits = s.academy.shelf();
        assert!(!hits.is_empty() && hits.iter().all(|(_, ch)| !ch.is_empty()));
        act(&mut s, AcademyAction::Search(String::new()));
        act(&mut s, AcademyAction::Category(Some("Databases".into())));
        assert!(s.academy.shelf().len() < all);
        let _ = std::fs::remove_dir_all(&data);
    }

    /// Answers stick (the first choice counts), and a new chapter clears them.
    #[test]
    fn quiz_answers() {
        let (mut s, data) = reader("quiz");
        act(
            &mut s,
            AcademyAction::Open {
                tutorial: "python".into(),
                chapter: None,
            },
        );
        act(
            &mut s,
            AcademyAction::Answer {
                question: 0,
                choice: 1,
            },
        );
        act(
            &mut s,
            AcademyAction::Answer {
                question: 0,
                choice: 2,
            },
        );
        assert_eq!(
            s.academy.reading.as_ref().unwrap().answers.get(&0),
            Some(&1)
        );
        act(&mut s, AcademyAction::Next);
        assert!(s.academy.reading.as_ref().unwrap().answers.is_empty());
        let _ = std::fs::remove_dir_all(&data);
    }

    /// Try it writes the example into the playground project and queues its
    /// run; an edited copy is kept, not overwritten.
    #[test]
    fn try_it_writes_and_runs() {
        let (mut s, data) = reader("tryit");
        act(
            &mut s,
            AcademyAction::Open {
                tutorial: "python".into(),
                chapter: None,
            },
        );
        let fx = act(&mut s, AcademyAction::TryIt(0));
        let root = data.join("academy/playground/python");
        assert_eq!(s.project.root.as_deref(), Some(root.as_path()));
        assert!(!s.welcome);
        let file = s
            .active_tab()
            .and_then(|t| t.path.clone())
            .expect("example open");
        assert!(file.starts_with(&root) && file.ends_with("main.py"));
        assert!(in_playground(s.academy.paths.as_ref().unwrap(), &file));
        assert!(
            fx.iter().any(|c| matches!(c, Command::StartRun(_))),
            "{fx:?}"
        );

        // Edit it on disk; Try it keeps the edit.
        s.apply(Command::StopRun);
        s.run.status = RunStatus::Idle;
        std::fs::write(&file, "print('mine')\n").unwrap();
        act(&mut s, AcademyAction::TryIt(0));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "print('mine')\n");
        let _ = std::fs::remove_dir_all(&data);
    }
}
