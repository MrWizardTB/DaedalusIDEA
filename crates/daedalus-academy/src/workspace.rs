//! A learner's project for a course: `<data>/academy/workspaces/<course>/`,
//! a real folder the IDE opens like any project.
//!
//! Starting a stage writes that stage's files into it (the learner's work on
//! other files stays). Check copies the hidden verification files in, runs the
//! stage's command, then [`remove_hidden`] takes them out again.

use std::path::{Path, PathBuf};

use crate::course::{Stage, safe_rel};

/// Marker file: which course and stage the folder holds.
pub const MARKER: &str = ".academy-stage";

fn write_all(dir: &Path, files: &[(String, String)]) -> Result<Vec<PathBuf>, String> {
    let mut written = Vec::with_capacity(files.len());
    for (rel, text) in files {
        if !safe_rel(rel) {
            return Err(format!("unsafe path: {rel}"));
        }
        let path = dir.join(rel);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        std::fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
        written.push(path);
    }
    Ok(written)
}

/// Write `stage`'s files into `dir` and record which stage it is. Returns the
/// files written, first the ones with answer placeholders.
pub fn start(dir: &Path, course: &str, stage: &Stage) -> Result<Vec<PathBuf>, String> {
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut written = write_all(dir, &stage.files)?;
    std::fs::write(dir.join(MARKER), format!("{course}\n{}\n", stage.id))
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    let has_todo = |p: &PathBuf| {
        std::fs::read_to_string(p).is_ok_and(|t| t.lines().any(crate::course::is_placeholder))
    };
    written.sort_by_key(|p| !has_todo(p));
    Ok(written)
}

/// (course, stage) a workspace folder holds, if it is one.
pub fn stage_of(dir: &Path) -> Option<(String, String)> {
    let text = std::fs::read_to_string(dir.join(MARKER)).ok()?;
    let mut lines = text.lines();
    Some((lines.next()?.to_owned(), lines.next()?.to_owned()))
}

/// Put the stage's hidden verification files in place for Check.
pub fn install_hidden(dir: &Path, stage: &Stage) -> Result<(), String> {
    write_all(dir, &stage.hidden).map(drop)
}

/// Take the hidden files out again (empty folders they created go too).
pub fn remove_hidden(dir: &Path, stage: &Stage) {
    for (rel, _) in &stage.hidden {
        if !safe_rel(rel) {
            continue;
        }
        let path = dir.join(rel);
        let _ = std::fs::remove_file(&path);
        let mut parent = path.parent();
        while let Some(p) = parent.filter(|p| *p != dir) {
            if std::fs::remove_dir(p).is_err() {
                break;
            }
            parent = p.parent();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{Course, tests::sample};

    #[test]
    fn start_check_and_clean_up() {
        let dir = std::env::temp_dir().join(format!("academy-ws-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let course = Course::parse(&sample()).unwrap();
        let stage = &course.stages[0];
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("notes.txt"), "mine").unwrap();
        let files = start(&dir, "demo", stage).unwrap();
        assert_eq!(files, vec![dir.join("main.py")]);
        assert_eq!(stage_of(&dir), Some(("demo".into(), "one".into())));
        assert_eq!(
            std::fs::read_to_string(dir.join("notes.txt")).unwrap(),
            "mine"
        );

        install_hidden(&dir, stage).unwrap();
        assert!(dir.join("test_main.py").is_file());
        remove_hidden(&dir, stage);
        assert!(!dir.join("test_main.py").exists());
        assert!(dir.join("main.py").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
