//! Headless checks for milestone 8 windows: Structure, Database, Gradle,
//! Profiler, Debugger and Plugins.

#![allow(dead_code)]

use std::path::PathBuf;

use daedalus_core::{AppState, Command, CommandBus, WindowId};
use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, pos2, vec2};

struct Harness {
    ctx: egui::Context,
    state: AppState,
    texts: Vec<(Rect, String)>,
}

impl Harness {
    fn new(state: AppState) -> Self {
        let ctx = egui::Context::default();
        daedalus_ui::theme::install(&ctx);
        let mut h = Self {
            ctx,
            state,
            texts: Vec::new(),
        };
        h.settle();
        h
    }

    fn frame(&mut self, events: Vec<Event>) {
        let mut bus = CommandBus::new();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1440.0, 900.0))),
            events,
            ..Default::default()
        };
        let mut out = self
            .ctx
            .run_ui(input, |ui| daedalus_ui::show(ui, &self.state, &mut bus));
        out.textures_delta.clear();
        self.texts = out
            .shapes
            .iter()
            .filter_map(|c| match &c.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.rect.translate(t.pos.to_vec2()),
                    t.galley.text().to_owned(),
                )),
                _ => None,
            })
            .collect();
        let cmds: Vec<Command> = bus.drain().collect();
        for c in cmds {
            // Run the repository read inline; other effects are not needed.
            for fx in self.state.apply(c) {
                run_effect(&mut self.state, fx);
            }
        }
    }

    fn settle(&mut self) {
        for _ in 0..4 {
            self.frame(vec![]);
        }
    }

    fn exact(&self, s: &str) -> bool {
        self.texts.iter().any(|(_, t)| t == s)
    }

    fn has(&self, s: &str) -> bool {
        self.texts.iter().any(|(_, t)| t.contains(s))
    }

    /// Last match: menus and modals paint above the panels.
    fn find(&self, s: &str) -> Pos2 {
        self.texts
            .iter()
            .rev()
            .find(|(_, t)| t == s)
            .unwrap_or_else(|| {
                panic!(
                    "no text {s:?} on screen: {:?}",
                    self.texts.iter().map(|t| &t.1).collect::<Vec<_>>()
                )
            })
            .0
            .center()
    }

    fn click_with(&mut self, label: &str, button: PointerButton) {
        let p = self.find(label);
        self.frame(vec![Event::PointerMoved(p)]);
        let ev = |pressed| Event::PointerButton {
            pos: p,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![ev(true)]);
        self.frame(vec![ev(false)]);
        self.settle();
    }

    fn click(&mut self, label: &str) {
        self.click_with(label, PointerButton::Primary);
    }

    fn key(&mut self, key: Key) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![ev(true), ev(false)]);
        self.settle();
    }
}

/// Run the background jobs these windows start, inline.
fn run_effect(state: &mut AppState, fx: Command) {
    let next = match fx {
        Command::VcsRefresh(root) => {
            let snap = daedalus_core::vcs::snapshot(&root, 100);
            state.apply(Command::VcsLoaded(Box::new(snap)))
        }
        Command::DbLoad(path) => {
            let schema = Box::new(daedalus_core::database::schema(&path));
            state.apply(Command::DbLoaded { path, schema })
        }
        Command::DbRun { path, sql } => {
            let result = Box::new(daedalus_core::database::run(&path, &sql));
            state.apply(Command::DbRan { path, result })
        }
        _ => Vec::new(),
    };
    for c in next {
        run_effect(state, c);
    }
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("daedalus-ui-m8-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

const SOLVER: &str = "class ThreadSolver(val width: Int, val height: Int) {\n    private val cells: Array<BooleanArray> = arrayOf()\n    fun carve(seed: Long): Maze {\n        return Maze()\n    }\n    fun solve(from: Cell, to: Cell): List<Cell> = emptyList()\n}\ndata class Cell(val x: Int, val y: Int)\n";

#[test]
fn structure_lists_members_and_jumps() {
    let dir = tmp("structure");
    std::fs::write(dir.join("settings.gradle.kts"), "").unwrap();
    std::fs::write(dir.join("ThreadSolver.kt"), SOLVER).unwrap();
    let mut state = AppState::default();
    state.apply(Command::OpenProject(dir.clone()));
    let root = state.project.root.clone().unwrap();
    state.apply(Command::OpenFile(root.join("ThreadSolver.kt")));
    state.apply(Command::ShowWindow(WindowId::Structure));
    let mut h = Harness::new(state);
    for s in [
        "Structure",
        "ThreadSolver.kt",
        "Filter members",
        "ThreadSolver",
        "width: Int",
        "cells: Array<BooleanArray>",
        "carve(seed: Long): Maze",
        "solve(from: Cell, to: Cell): List<Cell>",
        "data class",
        "7 members · 2 classes",
    ] {
        assert!(h.has(s), "{s:?} missing: {:?}", h.texts);
    }
    h.click("carve(seed: Long): Maze");
    assert_eq!(
        h.state.active_tab().unwrap().buffer.cursor_line_col().line,
        2
    );
    h.state.apply(Command::StructureView(
        daedalus_core::StructureViewAction::SetFilter("ce".into()),
    ));
    h.settle();
    assert!(h.exact("cells: Array<BooleanArray>") && !h.exact("carve(seed: Long): Maze"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn database_shows_tables_and_runs_sql() {
    let dir = tmp("db");
    std::fs::create_dir_all(dir.join("data")).unwrap();
    let db = dir.join("data/maze.sqlite");
    std::fs::write(&db, "").unwrap();
    daedalus_core::database::run(
        &db,
        "create table mazes (id integer primary key, width int, height int, seed int);
         create table runs (id integer primary key, seed int, steps int, duration text);
         insert into runs (seed, steps, duration) values (42, 187, '1.4 s'), (7, 164, '1.1 s'), (3, 99, '0.5 s');",
    )
    .unwrap();
    let mut state = AppState::default();
    state.apply(Command::OpenProject(dir.clone()));
    let mut h = Harness::new(state);
    for fx in h.state.apply(Command::ShowWindow(WindowId::Database)) {
        run_effect(&mut h.state, fx);
    }
    h.settle();
    for s in [
        "Database",
        "maze.sqlite ▾",
        "● Connected",
        "▶ Run",
        "↻ Refresh",
        "Tables",
        "mazes",
        "runs",
        "3 rows",
    ] {
        assert!(h.has(s), "{s:?} missing: {:?}", h.texts);
    }
    h.click("mazes");
    assert!(h.has("width") && h.has("seed"), "columns of mazes");
    h.state.apply(Command::Db(daedalus_core::DbAction::SetSql(
        "SELECT id, seed, steps, duration FROM runs WHERE steps > 100 ORDER BY steps DESC;".into(),
    )));
    h.click("▶ Run");
    for s in [
        "id", "seed", "steps", "duration", "187", "164", "1.4 s", "2 rows",
    ] {
        assert!(h.has(s), "{s:?} missing in results: {:?}", h.texts);
    }
    assert!(!h.exact("99"));
    let _ = std::fs::remove_dir_all(dir);
}
