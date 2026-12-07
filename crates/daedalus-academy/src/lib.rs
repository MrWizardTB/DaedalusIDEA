//! Daedalus Academy: guided coding courses, built only into the Academy
//! edition (`edition-academy`). The professional editions never link it.
//!
//! - [`course`]: the course format and its checks;
//! - [`package`]: `.dacademy` zips (import / export);
//! - [`store`]: progress, skill tree, the Daedalus Learn v4 import;
//! - [`workspace`]: the learner's project folder per course;
//! - [`studio`]: Educator Studio (authoring a course);
//! - [`markdown`]: theory pages.
//!
//! Nothing here runs until the Academy is first used: the catalog is parsed
//! and the store opened on demand.

pub mod course;
pub mod markdown;
pub mod package;
pub mod store;
pub mod studio;
pub mod workspace;

use std::path::{Path, PathBuf};

pub use course::{Course, Files, Stage};

mod builtin {
    include!(concat!(env!("OUT_DIR"), "/builtin_courses.rs"));
}

/// Where a course in the catalog comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// Shipped with Daedalus Academy.
    Builtin,
    /// Imported from a `.dacademy` package into the user's course folder.
    Installed(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub course: Course,
    pub source: Source,
}

/// The built-in courses' files, by course folder.
pub fn builtin_files() -> Vec<Files> {
    let mut out: Vec<(&str, Files)> = Vec::new();
    for (course, rel, bytes) in builtin::FILES {
        match out.iter_mut().find(|(c, _)| c == course) {
            Some((_, files)) => {
                files.insert((*rel).to_owned(), bytes.to_vec());
            }
            None => out.push((course, Files::from([((*rel).to_owned(), bytes.to_vec())]))),
        }
    }
    out.into_iter().map(|(_, f)| f).collect()
}

/// Built-in courses, then the ones installed under `installed` (a course
/// with the id of a built-in one replaces it). Courses that fail to parse
/// are reported, not dropped silently.
pub fn catalog(installed: &Path) -> (Vec<Entry>, Vec<String>) {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    for files in builtin_files() {
        match Course::parse(&files) {
            Ok(course) => entries.push(Entry {
                course,
                source: Source::Builtin,
            }),
            Err(e) => errors.push(format!("built-in course: {e}")),
        }
    }
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(installed)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && !p
                    .file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with('.'))
        })
        .collect();
    dirs.sort();
    for dir in dirs {
        match course::read_dir(&dir, package::MAX_BYTES).and_then(|f| Course::parse(&f)) {
            Ok(course) => {
                entries.retain(|e: &Entry| e.course.id != course.id);
                entries.push(Entry {
                    course,
                    source: Source::Installed(dir),
                });
            }
            Err(e) => errors.push(format!("{}: {e}", dir.display())),
        }
    }
    (entries, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_courses_parse_and_are_complete() {
        let (entries, errors) = catalog(Path::new("/nonexistent"));
        assert!(errors.is_empty(), "{errors:?}");
        let ids: Vec<&str> = entries.iter().map(|e| e.course.id.as_str()).collect();
        for id in ["rust-first-steps", "python-first-steps", "web-first-steps"] {
            assert!(ids.contains(&id), "missing built-in course {id}: {ids:?}");
        }
        for e in &entries {
            for s in &e.course.stages {
                assert!(
                    !s.theory.trim().is_empty(),
                    "{}/{}: no theory",
                    e.course.id,
                    s.id
                );
                assert!(
                    s.hints.len() >= 2,
                    "{}/{}: needs progressive hints",
                    e.course.id,
                    s.id
                );
                assert!(
                    !s.hidden.is_empty(),
                    "{}/{}: no hidden check",
                    e.course.id,
                    s.id
                );
                let todos = s
                    .files
                    .iter()
                    .filter(|(_, t)| t.lines().any(course::is_placeholder))
                    .count();
                assert!(todos > 0, "{}/{}: no answer placeholder", e.course.id, s.id);
                for (rel, _) in &s.files {
                    if s.files
                        .iter()
                        .any(|(p, t)| p == rel && t.lines().any(course::is_placeholder))
                    {
                        assert!(
                            s.reference(rel).is_some(),
                            "{}/{}: {rel} has no reference",
                            e.course.id,
                            s.id
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn installed_course_replaces_builtin() {
        let dir = std::env::temp_dir().join(format!("academy-cat-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (course, files) = {
            let f = course::tests::sample();
            (Course::parse(&f).unwrap(), f)
        };
        package::install(&course, &files, &dir).unwrap();
        std::fs::create_dir_all(dir.join("broken")).unwrap();
        let (entries, errors) = catalog(&dir);
        assert!(
            entries
                .iter()
                .any(|e| e.course.id == "demo" && e.source == Source::Installed(dir.join("demo")))
        );
        assert_eq!(errors.len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
