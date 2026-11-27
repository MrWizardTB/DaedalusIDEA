//! Run configurations (cargo / Gradle) and Run-console output handling.

use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::state::ConsoleKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    Cargo,
    Gradle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunConfig {
    /// Shown in the toolbar pill and the Run tab chip.
    pub name: String,
    pub kind: RunKind,
    pub program: String,
    pub args: Vec<String>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
}

impl RunConfig {
    /// `$ cargo run --color never` line echoed at the top of the console.
    pub fn command_line(&self) -> String {
        std::iter::once(self.program.as_str())
            .chain(self.args.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputStream {
    Stdout,
    Stderr,
}

/// Name from `[package] name` in Cargo.toml.
fn cargo_package_name(manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).ok()?;
    let value: toml::Table = text.parse().ok()?;
    value
        .get("package")?
        .get("name")?
        .as_str()
        .map(str::to_owned)
}

/// `rootProject.name = "x"` from settings.gradle(.kts).
fn gradle_project_name(root: &Path) -> Option<String> {
    ["settings.gradle.kts", "settings.gradle"]
        .iter()
        .filter_map(|f| std::fs::read_to_string(root.join(f)).ok())
        .flat_map(|text| text.lines().map(str::to_owned).collect::<Vec<_>>())
        .find(|l| l.contains("rootProject.name"))
        .and_then(|l| {
            let start = l.find(['"', '\''])? + 1;
            let end = l[start..].find(['"', '\''])? + start;
            Some(l[start..end].to_owned())
        })
}

/// Detect runnable configurations for a project root.
pub fn detect(root: &Path, config: &Config) -> Vec<RunConfig> {
    let dir_name = root
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "project".into());
    let mut out = Vec::new();
    let manifest = root.join("Cargo.toml");
    if manifest.is_file() {
        let mut args: Vec<String> = ["run", "--color", "never"].map(String::from).to_vec();
        args.extend(
            config
                .build
                .cargo_args
                .split_whitespace()
                .map(str::to_owned),
        );
        out.push(RunConfig {
            name: cargo_package_name(&manifest).unwrap_or_else(|| dir_name.clone()),
            kind: RunKind::Cargo,
            program: "cargo".into(),
            args,
            cwd: root.to_path_buf(),
            env: vec![("CARGO_TERM_COLOR".into(), "never".into())],
        });
    }
    let gradle = ["build.gradle.kts", "build.gradle"]
        .iter()
        .any(|f| root.join(f).is_file());
    if gradle {
        let wrapper = if cfg!(windows) {
            "gradlew.bat"
        } else {
            "gradlew"
        };
        let program = if config.build.gradle_use_wrapper && root.join(wrapper).is_file() {
            root.join(wrapper).display().to_string()
        } else {
            "gradle".into()
        };
        let mut args: Vec<String> = ["run", "--console=plain"].map(String::from).to_vec();
        if config.build.gradle_offline {
            args.push("--offline".into());
        }
        out.push(RunConfig {
            name: gradle_project_name(root).unwrap_or(dir_name),
            kind: RunKind::Gradle,
            program,
            args,
            cwd: root.to_path_buf(),
            env: Vec::new(),
        });
    }
    out
}

/// Remove ANSI escape sequences (tools that ignore `--color never`).
pub fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('[') => {
                for c in chars.by_ref() {
                    if ('@'..='~').contains(&c) {
                        break;
                    }
                }
            }
            Some(']') => {
                while let Some(c) = chars.next() {
                    if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Colour class for a line of build / program output.
pub fn classify(stream: OutputStream, line: &str) -> ConsoleKind {
    let t = line.trim_start();
    const STATUS: [&str; 11] = [
        "Compiling ",
        "Checking ",
        "Finished ",
        "Running ",
        "Blocking ",
        "Updating ",
        "Downloading ",
        "Downloaded ",
        "Locking ",
        "Fresh ",
        "> Task ",
    ];
    if t.starts_with("error") || t.contains("BUILD FAILED") || t.starts_with("FAILURE:") {
        ConsoleKind::Error
    } else if t.starts_with("warning") {
        ConsoleKind::Warning
    } else if t.starts_with("BUILD SUCCESSFUL") {
        ConsoleKind::Success
    } else if STATUS.iter().any(|p| t.starts_with(p)) || t.starts_with("-->") {
        ConsoleKind::Dim
    } else if stream == OutputStream::Stderr {
        // Program stderr is shown in red, cargo's own chatter is Dim above.
        ConsoleKind::Error
    } else {
        ConsoleKind::Normal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("daedalus-run-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn detects_cargo_with_package_name_and_extra_args() {
        let d = tmp("cargo");
        std::fs::write(d.join("Cargo.toml"), "[package]\nname = \"maze\"\n").unwrap();
        let mut cfg = Config::default();
        cfg.build.cargo_args = "--release --features x".into();
        let r = detect(&d, &cfg);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].name, "maze");
        assert_eq!(
            r[0].command_line(),
            "cargo run --color never --release --features x"
        );
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn detects_gradle_wrapper_and_project_name() {
        let d = tmp("gradle");
        std::fs::write(d.join("build.gradle.kts"), "").unwrap();
        std::fs::write(
            d.join("settings.gradle.kts"),
            "rootProject.name = \"labyrinth-core\"\n",
        )
        .unwrap();
        let mut cfg = Config::default();
        let r = detect(&d, &cfg);
        assert_eq!(r[0].name, "labyrinth-core");
        assert_eq!(r[0].program, "gradle", "no wrapper script present");
        std::fs::write(
            d.join(if cfg!(windows) {
                "gradlew.bat"
            } else {
                "gradlew"
            }),
            "",
        )
        .unwrap();
        cfg.build.gradle_offline = true;
        let r = detect(&d, &cfg);
        assert!(r[0].program.ends_with("gradlew") || r[0].program.ends_with("gradlew.bat"));
        assert!(r[0].args.contains(&"--offline".to_string()));
        assert!(detect(&tmp("empty"), &cfg).is_empty());
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn classifies_output() {
        use ConsoleKind::*;
        use OutputStream::*;
        assert_eq!(classify(Stderr, "   Compiling maze v0.1.0"), Dim);
        assert_eq!(classify(Stderr, "error[E0425]: cannot find value"), Error);
        assert_eq!(classify(Stderr, "warning: unused variable"), Warning);
        assert_eq!(classify(Stdout, "> Task :run"), Dim);
        assert_eq!(classify(Stdout, "BUILD SUCCESSFUL in 1s"), Success);
        assert_eq!(classify(Stdout, "Shortest path: 187"), Normal);
        assert_eq!(classify(Stderr, "panicked at main.rs"), Error);
    }

    #[test]
    fn strips_ansi() {
        assert_eq!(strip_ansi("\x1b[1;31merror\x1b[0m: x"), "error: x");
        assert_eq!(strip_ansi("\x1b]0;t\x07ok"), "ok");
        assert_eq!(strip_ansi("plain"), "plain");
    }
}
