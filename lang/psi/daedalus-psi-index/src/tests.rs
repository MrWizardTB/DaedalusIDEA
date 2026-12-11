use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use daedalus_lang::Language;
use daedalus_lang::edition::all_languages;
use daedalus_psi_core::PsiKind;

use super::*;

/// Distinct per run (tests of one run use distinct names).
fn unique() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos())
}

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("dd-psi-index-{}-{name}", unique()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

fn write(root: &Path, rel: &str, text: &str) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

fn project(name: &str) -> (PathBuf, Vec<PathBuf>) {
    let root = tmp(name);
    write(
        &root,
        "src/maze.rs",
        "pub struct Maze { width: u32 }\nimpl Maze {\n    pub fn solve(&self) -> bool { true }\n}\n",
    );
    write(
        &root,
        "tools/solver.py",
        "class ThreadSolver:\n    def solve(self):\n        pass\n\ndef main():\n    pass\n",
    );
    write(
        &root,
        "web/app.js",
        "export function startMaze() {}\nclass MazeView { render() {} }\n",
    );
    write(&root, "README.md", "# Maze\n");
    let files = ["README.md", "src/maze.rs", "tools/solver.py", "web/app.js"]
        .map(PathBuf::from)
        .to_vec();
    (root, files)
}

fn refs(files: &[PathBuf]) -> impl Iterator<Item = &Path> {
    files.iter().map(PathBuf::as_path)
}

#[test]
fn indexes_and_queries_across_languages() {
    let _g = all_languages();
    let (root, files) = project("query");
    let mut idx = StubIndex::new();
    let stats = idx.refresh(&root, refs(&files), &AtomicBool::new(false));
    assert_eq!(stats.parsed, 3, "markdown is not indexed");
    assert_eq!(idx.file_count(), 3);
    let maze = idx.get(Path::new("src/maze.rs")).unwrap();
    assert_eq!(maze.language, "Rust");
    let solve = maze.stubs.iter().find(|s| s.name == "solve").unwrap();
    assert_eq!(solve.kind, PsiKind::Method);
    assert_eq!(solve.container.as_deref(), Some("Maze"));
    assert_eq!(solve.line, 2);

    let hits = idx.query("maze", 10);
    let names: Vec<&str> = hits.iter().map(|h| h.stub.name.as_str()).collect();
    assert_eq!(names[0], "Maze", "{names:?}");
    assert!(names.contains(&"MazeView") && names.contains(&"startMaze"));
    let hits = idx.query("ts", 10);
    assert_eq!(hits[0].stub.name, "ThreadSolver");
    assert_eq!(hits[0].path, Path::new("tools/solver.py"));
    let types = idx.query_where("", 100, PsiKind::is_type);
    assert_eq!(types.len(), 3);
    assert_eq!(idx.find("solve", None).len(), 2);
    assert_eq!(idx.find("solve", Some(PsiKind::Function)).len(), 0);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn refresh_only_parses_changed_files() {
    let _g = all_languages();
    let (root, mut files) = project("refresh");
    let mut idx = StubIndex::new();
    idx.refresh(&root, refs(&files), &AtomicBool::new(false));
    let again = idx.refresh(&root, refs(&files), &AtomicBool::new(false));
    assert_eq!((again.parsed, again.reused), (0, 3));
    // One file changes, one disappears.
    write(&root, "tools/solver.py", "def other():\n    pass\n");
    files.retain(|f| f != Path::new("web/app.js"));
    let s = idx.refresh(&root, refs(&files), &AtomicBool::new(false));
    assert_eq!((s.parsed, s.reused, s.removed), (1, 1, 1));
    assert!(idx.find("ThreadSolver", None).is_empty());
    assert_eq!(idx.find("other", None).len(), 1);
    // Single-file update from an editor buffer.
    idx.index_text("src/maze.rs", Language::Rust, "fn fresh() {}\n", 0);
    assert_eq!(idx.find("fresh", Some(PsiKind::Function)).len(), 1);
    assert!(idx.find("Maze", None).is_empty());
    // A touched but identical file is not parsed again.
    write(&root, "src/maze.rs", "fn fresh() {}\n");
    assert!(!idx.update_file(&root, Path::new("src/maze.rs")));
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn persistence_round_trip() {
    let _g = all_languages();
    let (root, files) = project("store");
    let mut idx = StubIndex::new();
    idx.refresh(&root, refs(&files), &AtomicBool::new(false));
    let db = root.join("cache/psi/stubs.db");
    idx.save(&db).unwrap();
    let loaded = StubIndex::load(&db).unwrap();
    assert_eq!(loaded, idx);
    // Incremental: one file replaced, one removed, through the store.
    let mut store = StubStore::open(&db).unwrap();
    let mut changed = idx.clone();
    changed.index_text("src/maze.rs", Language::Rust, "struct Other;\n", 5);
    store
        .save_file(
            Path::new("src/maze.rs"),
            changed.get(Path::new("src/maze.rs")).unwrap(),
        )
        .unwrap();
    store.remove_file(Path::new("web/app.js")).unwrap();
    changed.remove_file(Path::new("web/app.js"));
    assert_eq!(store.load().unwrap(), changed);
    // Loaded stubs are fresh: nothing to parse on reopen.
    let mut reopened = StubIndex::load(&db).unwrap();
    reopened.set_file(
        "src/maze.rs",
        idx.get(Path::new("src/maze.rs")).unwrap().clone(),
    );
    let s = reopened.refresh(&root, refs(&files), &AtomicBool::new(false));
    assert_eq!(s.parsed, 1, "only the file removed from the store: {s:?}");
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn hash_is_stable() {
    assert_eq!(content_hash(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(content_hash(b"a"), 0xaf63_dc4c_8601_ec8c);
}
