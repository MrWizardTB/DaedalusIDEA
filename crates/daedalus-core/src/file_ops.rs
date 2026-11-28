//! File-system actions of the Project tool window: New File / Directory,
//! Rename and Delete, plus the starter text for new source files.

use std::io;
use std::path::{Path, PathBuf};

/// Check a name typed into New File / New Directory / Rename. `nested`
/// allows `a/b/c.rs` (new items create their parent directories).
pub fn validate_name(name: &str, nested: bool) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Enter a name".into());
    }
    if name.contains('\0') {
        return Err("Name contains an invalid character".into());
    }
    if !nested && (name.contains('/') || name.contains('\\')) {
        return Err("Name cannot contain / or \\".into());
    }
    // Split by hand: `Path::components` silently drops `.` segments.
    for seg in name.split(['/', '\\']) {
        if seg == "." || seg == ".." {
            return Err("Name cannot contain . or .. segments".into());
        }
    }
    if Path::new(name).has_root() || name.starts_with(['/', '\\']) {
        return Err("Use a name relative to the selected folder".into());
    }
    if name.split(['/', '\\']).any(str::is_empty) && !name.ends_with(['/', '\\']) {
        return Err("Name cannot contain empty segments".into());
    }
    if name.ends_with('/') || name.ends_with('\\') {
        return Err("Name cannot end with a separator".into());
    }
    Ok(())
}

fn exists_error(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::AlreadyExists,
        format!(
            "'{}' already exists",
            path.file_name().unwrap_or_default().to_string_lossy()
        ),
    )
}

/// Create `dir/name` (parents included) with `contents`; never overwrites.
pub fn create_file(dir: &Path, name: &str, contents: &str) -> io::Result<PathBuf> {
    validate_name(name, true).map_err(io::Error::other)?;
    let path = dir.join(name.trim());
    if path.exists() {
        return Err(exists_error(&path));
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    f.write_all(contents.as_bytes())?;
    Ok(path)
}

/// Create `dir/name` and any missing parents; fails if it already exists.
pub fn create_dir(dir: &Path, name: &str) -> io::Result<PathBuf> {
    validate_name(name, true).map_err(io::Error::other)?;
    let path = dir.join(name.trim());
    if path.exists() {
        return Err(exists_error(&path));
    }
    std::fs::create_dir_all(&path)?;
    Ok(path)
}

/// Rename `path` within its directory; fails if the new name is taken
/// (a change of letter case alone is allowed).
pub fn rename(path: &Path, new_name: &str) -> io::Result<PathBuf> {
    validate_name(new_name, false).map_err(io::Error::other)?;
    let parent = path.parent().ok_or_else(|| io::Error::other("no parent"))?;
    let to = parent.join(new_name.trim());
    if to == path {
        return Ok(to);
    }
    let case_only = to.to_string_lossy().to_lowercase() == path.to_string_lossy().to_lowercase();
    if to.exists() && !case_only {
        return Err(exists_error(&to));
    }
    std::fs::rename(path, &to)?;
    Ok(to)
}

/// Delete a file, or a directory with everything in it.
pub fn delete(path: &Path) -> io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    }
}

/// `path` with the `from` prefix replaced by `to` (for renamed folders).
pub fn rebase(path: &Path, from: &Path, to: &Path) -> Option<PathBuf> {
    path.strip_prefix(from).ok().map(|rest| {
        if rest.as_os_str().is_empty() {
            to.to_path_buf()
        } else {
            to.join(rest)
        }
    })
}

/// JVM package for a file under `src/<set>/java|kotlin/…`, e.g.
/// `src/main/kotlin/dev/maze/Cell.kt` → `dev.maze`.
pub fn jvm_package(path: &Path) -> Option<String> {
    let parts: Vec<String> = path
        .parent()?
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let at = parts
        .windows(3)
        .rposition(|w| w[0] == "src" && matches!(w[2].as_str(), "java" | "kotlin"))?;
    let pkg = &parts[at + 3..];
    if pkg.is_empty() || pkg.iter().any(|p| p.contains('.') || p.contains('-')) {
        return None;
    }
    Some(pkg.join("."))
}

/// Starter text for a new file, by extension: a class for Java, a package
/// line for Kotlin and Go, a shebang for shell scripts.
pub fn template(path: &Path) -> String {
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let ident = !stem.is_empty()
        && stem.chars().all(|c| c.is_alphanumeric() || c == '_')
        && !stem.starts_with(|c: char| c.is_ascii_digit());
    let package = |kw_end: &str| {
        jvm_package(path)
            .map(|p| format!("package {p}{kw_end}\n\n"))
            .unwrap_or_default()
    };
    match ext {
        "java" if ident => format!("{}public class {stem} {{\n}}\n", package(";")),
        "kt" => package(""),
        "go" => {
            let pkg = path
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().replace(['-', '.'], "_"))
                .filter(|_| stem != "main")
                .unwrap_or_else(|| "main".into());
            format!("package {pkg}\n")
        }
        "sh" | "bash" => "#!/usr/bin/env bash\nset -euo pipefail\n\n".into(),
        "py" if stem == "__main__" => "def main() -> None:\n    pass\n\n\nmain()\n".into(),
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("daedalus-fileops-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn names_are_validated() {
        assert!(validate_name("main.rs", false).is_ok());
        assert!(validate_name("a/b.rs", true).is_ok());
        assert!(validate_name("a/b.rs", false).is_err());
        assert!(validate_name("", true).is_err());
        assert!(validate_name("  ", true).is_err());
        assert!(validate_name("../x", true).is_err());
        assert!(validate_name("/etc/x", true).is_err());
        assert!(validate_name("a/./b", true).is_err());
    }

    #[test]
    fn create_rename_delete() {
        let d = tmp("crud");
        let f = create_file(&d, "src/deep/a.txt", "hi").unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "hi");
        assert!(
            create_file(&d, "src/deep/a.txt", "x").is_err(),
            "never overwrites"
        );
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "hi");
        let sub = create_dir(&d, "pkg/inner").unwrap();
        assert!(sub.is_dir());
        assert!(create_dir(&d, "pkg/inner").is_err());

        let g = rename(&f, "b.txt").unwrap();
        assert!(g.is_file() && !f.exists());
        create_file(&d, "src/deep/c.txt", "").unwrap();
        assert!(rename(&g, "c.txt").is_err(), "target taken");
        let renamed = rename(&d.join("src"), "source").unwrap();
        assert!(renamed.join("deep/b.txt").is_file());

        delete(&renamed).unwrap();
        assert!(!renamed.exists());
        delete(&sub).unwrap();
        assert!(!sub.exists() && d.join("pkg").is_dir());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn templates_and_packages() {
        let p = Path::new("/p/src/main/kotlin/dev/maze/Cell.kt");
        assert_eq!(jvm_package(p).as_deref(), Some("dev.maze"));
        assert_eq!(template(p), "package dev.maze\n\n");
        assert_eq!(
            template(Path::new("/p/src/test/java/a/b/MazeTest.java")),
            "package a.b;\n\npublic class MazeTest {\n}\n"
        );
        assert_eq!(
            template(Path::new("/p/src/main/java/Main.java")),
            "public class Main {\n}\n"
        );
        assert_eq!(
            template(Path::new("/p/cmd/maze-tool/util.go")),
            "package maze_tool\n"
        );
        assert_eq!(template(Path::new("/p/cmd/x/main.go")), "package main\n");
        assert!(template(Path::new("/p/run.sh")).starts_with("#!/usr/bin/env bash"));
        assert_eq!(template(Path::new("/p/notes.md")), "");
        assert_eq!(
            rebase(Path::new("/a/b/c.rs"), Path::new("/a/b"), Path::new("/a/z")),
            Some(PathBuf::from("/a/z/c.rs"))
        );
    }
}
