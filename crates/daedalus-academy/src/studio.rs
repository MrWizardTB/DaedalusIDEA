//! Educator Studio: write a course as an ordinary project folder.
//!
//! File › New › Academy Course makes the skeleton ([`new_course`]); the
//! Academy window then adds stages, marks a selection in a stage file as an
//! answer placeholder (the original goes to `solution/`), adds hidden
//! verification tests and exports the `.dacademy` package.

use std::path::{Path, PathBuf};

use crate::course::{CourseToml, FORMAT, StageToml, valid_id};

/// Turn a title into an id: `Rust HTTP Server` → `rust-http-server`.
pub fn slug(title: &str) -> String {
    let mut out = String::new();
    for c in title.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    let out = out
        .trim_end_matches('-')
        .chars()
        .take(48)
        .collect::<String>();
    if out.is_empty() { "course".into() } else { out }
}

/// The default check command for a language (what a stage runs on Check).
pub fn default_check(language: &str) -> Vec<String> {
    let v = |a: &[&str]| a.iter().map(|s| (*s).to_owned()).collect();
    match language {
        "Rust" => v(&["cargo", "test", "--quiet"]),
        "Python" => v(&["python3", "-m", "unittest", "-v"]),
        "Go" => v(&["go", "test", "./..."]),
        "JavaScript" | "TypeScript" | "HTML" | "CSS" => v(&["node", "--test"]),
        _ => v(&["sh", "-c", "echo 'Set [check] run in stage.toml' && exit 1"]),
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn stage_skeleton(dir: &Path, title: &str, language: &str) -> Result<(), String> {
    let meta = StageToml {
        title: title.to_owned(),
        concepts: Vec::new(),
        hints: vec![
            "First hint: point at the idea.".into(),
            "Second hint: closer to the answer.".into(),
        ],
        check: crate::course::Check {
            run: default_check(language),
        },
    };
    write(
        &dir.join("stage.toml"),
        &toml::to_string_pretty(&meta).map_err(|e| e.to_string())?,
    )?;
    write(
        &dir.join("theory.md"),
        &format!("# {title}\n\nExplain the idea here. Use `code`, lists and fenced code blocks.\n"),
    )?;
    write(
        &dir.join("files/README.md"),
        &format!("# {title}\n\nThe learner's files go in this folder.\n"),
    )?;
    for sub in ["solution", "hidden"] {
        std::fs::create_dir_all(dir.join(sub)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Make a new course folder `parent/<slug>` with one stage; returns it.
pub fn new_course(parent: &Path, title: &str, language: &str) -> Result<PathBuf, String> {
    let id = slug(title);
    let dir = parent.join(&id);
    if dir.exists() {
        return Err(format!("{} already exists", dir.display()));
    }
    let head = CourseToml {
        format: FORMAT,
        id,
        title: title.to_owned(),
        language: language.to_owned(),
        summary: String::new(),
        author: String::new(),
        stages: vec!["stage-1".into()],
    };
    write(
        &dir.join("course.toml"),
        &toml::to_string_pretty(&head).map_err(|e| e.to_string())?,
    )?;
    stage_skeleton(&dir.join("stages/stage-1"), "Stage 1", language)?;
    Ok(dir)
}

fn read_head(course: &Path) -> Result<CourseToml, String> {
    let path = course.join("course.toml");
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("course.toml: {e}"))
}

/// Add a stage after the last one; returns its id.
pub fn add_stage(course: &Path, title: &str) -> Result<String, String> {
    let mut head = read_head(course)?;
    let id = (head.stages.len() + 1..)
        .map(|n| format!("stage-{n}"))
        .find(|id| !head.stages.contains(id) && !course.join("stages").join(id).exists())
        .unwrap_or_default();
    stage_skeleton(&course.join("stages").join(&id), title, &head.language)?;
    head.stages.push(id.clone());
    write(
        &course.join("course.toml"),
        &toml::to_string_pretty(&head).map_err(|e| e.to_string())?,
    )?;
    Ok(id)
}

/// Where `file` sits in a course: (stage id, path relative to `files/`).
pub fn stage_file(course: &Path, file: &Path) -> Option<(String, String)> {
    let rel = file.strip_prefix(course.join("stages")).ok()?;
    let mut parts = rel
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned());
    let stage = parts.next()?;
    (parts.next()? == "files").then_some(())?;
    let rest: Vec<String> = parts.collect();
    (!rest.is_empty() && valid_id(&stage)).then(|| (stage, rest.join("/")))
}

/// A TODO comment in the file's language (`//`, `#`, `--` or `<!-- -->`).
fn todo_comment(rel: &str, hint: &str) -> String {
    let ext = rel.rsplit('.').next().unwrap_or("");
    match ext {
        "py" | "rb" | "sh" | "toml" | "yaml" | "yml" | "r" | "pl" => format!("# TODO: {hint}"),
        "lua" | "luau" | "sql" | "hs" => format!("-- TODO: {hint}"),
        "html" | "htm" | "xml" | "md" | "vue" | "svelte" => format!("<!-- TODO: {hint} -->"),
        "css" | "scss" | "less" => format!("/* TODO: {hint} */"),
        _ => format!("// TODO: {hint}"),
    }
}

/// Mark `text[start..end]` (byte offsets of `file`, a stage file) as an answer
/// placeholder: the file as it is now becomes the stage's reference in
/// `solution/` (unless one exists), and the selection is replaced by a TODO
/// comment. Returns the new text of `file` (not written: the editor owns it).
pub fn mark_placeholder(
    course: &Path,
    file: &Path,
    text: &str,
    start: usize,
    end: usize,
    hint: &str,
) -> Result<String, String> {
    let (stage, rel) = stage_file(course, file)
        .ok_or("Select code in a file under stages/<stage>/files/ of this course")?;
    if start >= end
        || end > text.len()
        || !text.is_char_boundary(start)
        || !text.is_char_boundary(end)
    {
        return Err("Select the answer first".into());
    }
    let reference = course
        .join("stages")
        .join(&stage)
        .join("solution")
        .join(&rel);
    if !reference.exists() {
        write(&reference, text)?;
    }
    // Whole lines selected: one TODO line at their indentation.
    let line_start = text[..start].rfind('\n').map_or(0, |i| i + 1);
    let indent: String = text[line_start..]
        .chars()
        .take_while(|c| *c == ' ' || *c == '\t')
        .collect();
    let whole_lines = text[line_start..start].trim().is_empty()
        && (end == text.len() || text[end..].starts_with('\n') || text[..end].ends_with('\n'));
    let hint = if hint.trim().is_empty() {
        "write this part"
    } else {
        hint.trim()
    };
    let comment = todo_comment(&rel, hint);
    let new = if whole_lines {
        let keep_nl = if text[..end].ends_with('\n') {
            "\n"
        } else {
            ""
        };
        format!(
            "{}{indent}{comment}{keep_nl}{}",
            &text[..line_start],
            &text[end..]
        )
    } else {
        format!("{}{comment}{}", &text[..start], &text[end..])
    };
    Ok(new)
}

/// A new hidden verification file for `stage` (empty), returned to open.
pub fn new_hidden(course: &Path, stage: &str, rel: &str) -> Result<PathBuf, String> {
    if !crate::course::safe_rel(rel) || !valid_id(stage) {
        return Err(format!("not a valid file name: {rel}"));
    }
    let path = course.join("stages").join(stage).join("hidden").join(rel);
    if !path.exists() {
        write(&path, "")?;
    }
    Ok(path)
}

/// Export the course folder as `<folder>/<id>.dacademy`; returns the path.
pub fn export(course: &Path) -> Result<PathBuf, String> {
    let files = crate::course::read_dir(course, crate::package::MAX_BYTES)?;
    let parsed = crate::course::Course::parse(&files)?;
    let out = course.join(format!("{}.dacademy", parsed.id));
    crate::package::export(&files, &out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("academy-studio-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn slugs() {
        assert_eq!(slug("Rust HTTP Server!"), "rust-http-server");
        assert_eq!(slug("  "), "course");
    }

    #[test]
    fn author_a_course_and_export_it() {
        let parent = tmp("author");
        let course = new_course(&parent, "My Python Course", "Python").unwrap();
        assert_eq!(add_stage(&course, "Loops").unwrap(), "stage-2");
        let file = course.join("stages/stage-1/files/main.py");
        let text = "def add(a, b):\n    return a + b\n";
        std::fs::write(&file, text).unwrap();
        let start = text.find("    return").unwrap();
        let new =
            mark_placeholder(&course, &file, text, start, text.len(), "return the sum").unwrap();
        assert_eq!(new, "def add(a, b):\n    # TODO: return the sum\n");
        assert_eq!(
            std::fs::read_to_string(course.join("stages/stage-1/solution/main.py")).unwrap(),
            text
        );
        let hidden = new_hidden(&course, "stage-1", "test_main.py").unwrap();
        assert!(hidden.is_file());
        let pkg = export(&course).unwrap();
        let (parsed, _) = crate::package::read(&pkg).unwrap();
        assert_eq!(parsed.stages.len(), 2);
        assert_eq!(parsed.stages[1].title, "Loops");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn placeholder_inside_a_line_and_outside_stage_files() {
        let parent = tmp("inline");
        let course = new_course(&parent, "Js", "JavaScript").unwrap();
        let file = course.join("stages/stage-1/files/app.js");
        let text = "const x = 1 + 2;\n";
        let new = mark_placeholder(&course, &file, text, 10, 15, "").unwrap();
        assert_eq!(new, "const x = // TODO: write this part;\n");
        assert!(mark_placeholder(&course, &course.join("course.toml"), text, 0, 3, "").is_err());
        assert!(mark_placeholder(&course, &file, text, 3, 3, "").is_err());
        let _ = std::fs::remove_dir_all(&parent);
    }
}
