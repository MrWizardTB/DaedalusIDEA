//! The course format: a folder (or a `.dacademy` zip of it) with
//!
//! ```text
//! course.toml                  format, id, title, language, summary, stages = [ids]
//! stages/<id>/stage.toml       title, concepts, hints, [check] run = [...]
//! stages/<id>/theory.md        the lesson (Markdown; $…$ math is shown as source)
//! stages/<id>/files/…          the learner's project at the start of the stage;
//!                              lines with `TODO` are answer placeholders
//! stages/<id>/solution/…       reference versions of files (for the reference diff)
//! stages/<id>/hidden/…         verification tests, copied in only while Check runs
//! ```
//!
//! Everything is parsed from a [`Files`] map, so built-in courses, folders and
//! zips load the same way.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// The course format this build reads and writes.
pub const FORMAT: u32 = 1;

/// Relative path (`/`-separated) → bytes.
pub type Files = BTreeMap<String, Vec<u8>>;

/// Folders never read into a course (build output, VCS, dependencies).
const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "__pycache__",
    ".venv",
    ".daedalus",
];

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct CourseToml {
    pub format: u32,
    pub id: String,
    pub title: String,
    /// Daedalus language display name (Rust, Python, HTML, …).
    pub language: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub stages: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct StageToml {
    pub title: String,
    #[serde(default)]
    pub concepts: Vec<String>,
    #[serde(default)]
    pub hints: Vec<String>,
    #[serde(default)]
    pub check: Check,
}

/// How Check verifies a stage: a command run in the workspace (with the
/// hidden files in place); exit code 0 passes.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct Check {
    pub run: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Course {
    pub id: String,
    pub title: String,
    pub language: String,
    pub summary: String,
    pub author: String,
    pub stages: Vec<Stage>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stage {
    pub id: String,
    pub title: String,
    pub theory: String,
    pub concepts: Vec<String>,
    pub hints: Vec<String>,
    pub check: Check,
    /// (relative path, text): the learner's files.
    pub files: Vec<(String, String)>,
    pub solution: Vec<(String, String)>,
    pub hidden: Vec<(String, String)>,
}

impl Stage {
    /// The reference text of `rel`, if the course has one.
    pub fn reference(&self, rel: &str) -> Option<&str> {
        self.solution
            .iter()
            .find(|(p, _)| p == rel)
            .map(|(_, t)| t.as_str())
    }
}

/// A short id: lowercase letters, digits and `-`, 1–64 characters.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A relative path that stays inside its folder: no `..`, no root, no `\`.
pub fn safe_rel(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains(':')
        && path
            .split('/')
            .all(|p| !p.is_empty() && p != "." && p != "..")
}

/// Whether a line of a learner's file is an answer placeholder.
pub fn is_placeholder(line: &str) -> bool {
    line.contains("TODO")
}

fn text(files: &Files, path: &str) -> Result<String, String> {
    let bytes = files.get(path).ok_or_else(|| format!("missing {path}"))?;
    String::from_utf8(bytes.clone()).map_err(|_| format!("{path} is not UTF-8 text"))
}

/// The files under `prefix/`, with the prefix removed, as text.
fn subtree(files: &Files, prefix: &str) -> Result<Vec<(String, String)>, String> {
    let prefix = format!("{prefix}/");
    files
        .iter()
        .filter_map(|(p, b)| p.strip_prefix(&prefix).map(|rel| (rel, p, b)))
        .map(|(rel, full, b)| {
            String::from_utf8(b.clone())
                .map(|t| (rel.to_owned(), t))
                .map_err(|_| format!("{full} is not UTF-8 text"))
        })
        .collect()
}

impl Course {
    /// Parse and check a course; every error names the file.
    pub fn parse(files: &Files) -> Result<Self, String> {
        if let Some(bad) = files.keys().find(|p| !safe_rel(p)) {
            return Err(format!("unsafe path in course: {bad}"));
        }
        let head: CourseToml = toml::from_str(&text(files, "course.toml")?)
            .map_err(|e| format!("course.toml: {e}"))?;
        if head.format > FORMAT {
            return Err(format!(
                "course.toml: format {} is newer than this Academy reads ({FORMAT}); update Daedalus Academy",
                head.format
            ));
        }
        if !valid_id(&head.id) {
            return Err(format!(
                "course.toml: id {:?} must be lowercase letters, digits and -",
                head.id
            ));
        }
        if head.title.trim().is_empty() {
            return Err("course.toml: title is empty".into());
        }
        if head.stages.is_empty() {
            return Err("course.toml: stages is empty".into());
        }
        let mut stages = Vec::with_capacity(head.stages.len());
        for id in &head.stages {
            if !valid_id(id) {
                return Err(format!(
                    "course.toml: stage id {id:?} must be lowercase letters, digits and -"
                ));
            }
            if stages.iter().any(|s: &Stage| &s.id == id) {
                return Err(format!("course.toml: stage {id} is listed twice"));
            }
            let dir = format!("stages/{id}");
            let meta: StageToml = toml::from_str(&text(files, &format!("{dir}/stage.toml"))?)
                .map_err(|e| format!("{dir}/stage.toml: {e}"))?;
            if meta.check.run.is_empty() {
                return Err(format!("{dir}/stage.toml: [check] run is empty"));
            }
            let theory = match files.get(&format!("{dir}/theory.md")) {
                Some(_) => text(files, &format!("{dir}/theory.md"))?,
                None => String::new(),
            };
            stages.push(Stage {
                id: id.clone(),
                title: meta.title,
                theory,
                concepts: meta.concepts,
                hints: meta.hints,
                check: meta.check,
                files: subtree(files, &format!("{dir}/files"))?,
                solution: subtree(files, &format!("{dir}/solution"))?,
                hidden: subtree(files, &format!("{dir}/hidden"))?,
            });
        }
        Ok(Self {
            id: head.id,
            title: head.title,
            language: head.language,
            summary: head.summary,
            author: head.author,
            stages,
        })
    }

    pub fn stage_index(&self, id: &str) -> Option<usize> {
        self.stages.iter().position(|s| s.id == id)
    }
}

/// Read a course folder into a [`Files`] map (skipping build output and
/// `.dacademy` files), at most `max_bytes` in all.
pub fn read_dir(root: &Path, max_bytes: u64) -> Result<Files, String> {
    let mut out = Files::new();
    let mut total = 0u64;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().map_err(|e| e.to_string())?;
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) {
                    stack.push(path);
                }
                continue;
            }
            if name.ends_with(".dacademy") {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .map_err(|e| e.to_string())?
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            total += bytes.len() as u64;
            if total > max_bytes {
                return Err(format!(
                    "course is larger than {} MB",
                    max_bytes / 1_000_000
                ));
            }
            out.insert(rel, bytes);
        }
    }
    Ok(out)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn sample() -> Files {
        let mut f = Files::new();
        let mut put = |p: &str, t: &str| {
            f.insert(p.to_owned(), t.as_bytes().to_vec());
        };
        put(
            "course.toml",
            "format = 1\nid = \"demo\"\ntitle = \"Demo\"\nlanguage = \"Python\"\nstages = [\"one\", \"two\"]\n",
        );
        put(
            "stages/one/stage.toml",
            "title = \"First\"\nconcepts = [\"functions\"]\nhints = [\"a\", \"b\"]\n[check]\nrun = [\"python3\", \"-m\", \"unittest\"]\n",
        );
        put("stages/one/theory.md", "# Functions\n");
        put(
            "stages/one/files/main.py",
            "def add(a, b):\n    # TODO: return the sum\n    pass\n",
        );
        put(
            "stages/one/solution/main.py",
            "def add(a, b):\n    return a + b\n",
        );
        put("stages/one/hidden/test_main.py", "import unittest\n");
        put(
            "stages/two/stage.toml",
            "title = \"Second\"\n[check]\nrun = [\"true\"]\n",
        );
        f
    }

    #[test]
    fn parses_a_course() {
        let c = Course::parse(&sample()).unwrap();
        assert_eq!(c.id, "demo");
        assert_eq!(c.stages.len(), 2);
        let s = &c.stages[0];
        assert_eq!(
            s.files,
            vec![(
                "main.py".into(),
                "def add(a, b):\n    # TODO: return the sum\n    pass\n".into()
            )]
        );
        assert_eq!(
            s.reference("main.py"),
            Some("def add(a, b):\n    return a + b\n")
        );
        assert_eq!(s.hidden.len(), 1);
        assert_eq!(s.hints, ["a", "b"]);
        assert_eq!(c.stages[1].theory, "");
        assert_eq!(c.stage_index("two"), Some(1));
    }

    #[test]
    fn rejects_bad_courses() {
        let mut f = sample();
        f.insert("../evil".into(), vec![]);
        assert!(Course::parse(&f).unwrap_err().contains("unsafe path"));

        let mut f = sample();
        f.insert(
            "course.toml".into(),
            b"format = 9\nid = \"demo\"\ntitle = \"x\"\nlanguage = \"Rust\"\nstages = [\"one\"]\n"
                .to_vec(),
        );
        assert!(Course::parse(&f).unwrap_err().contains("newer"));

        let mut f = sample();
        f.insert("stages/two/stage.toml".into(), b"title = \"x\"\n".to_vec());
        assert!(Course::parse(&f).unwrap_err().contains("run is empty"));

        let mut f = sample();
        f.remove("stages/two/stage.toml");
        assert!(
            Course::parse(&f)
                .unwrap_err()
                .contains("missing stages/two/stage.toml")
        );
    }

    #[test]
    fn ids_and_paths() {
        assert!(valid_id("rust-http-1"));
        assert!(!valid_id("Rust"));
        assert!(!valid_id(""));
        for bad in ["", "/etc/passwd", "a/../b", "a\\b", "C:/x", "a//b", "./a"] {
            assert!(!safe_rel(bad), "{bad}");
        }
        assert!(safe_rel("src/main.rs"));
        assert!(is_placeholder("    // TODO: write it"));
        assert!(!is_placeholder("fn main() {}"));
    }
}
