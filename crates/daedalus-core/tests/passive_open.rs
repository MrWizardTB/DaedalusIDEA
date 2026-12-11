//! Opening a project never runs project code (see `services::passive_vfs`).
//!
//! A fixture project full of things that execute when a tool touches them
//! (build.rs, an npm postinstall hook, setup.py, gradlew, a Makefile,
//! .envrc, a VS Code folder-open task, a planted language server) is
//! opened; then the effects of the open are carried out the way the app
//! does them (index, Git snapshot). None of them may run anything: the
//! marker file each script would create must not appear, and the project
//! folder must be unchanged.
//!
//! Language servers are only *resolved* here (they must come from PATH /
//! the vault / daedalus-ls, never the project), not started. Open gap
//! (v6): a started server is third-party code with its own defaults;
//! rust-analyzer runs `build.rs` and proc macros when it loads a Cargo
//! workspace (`cargo.buildScripts.enable`, `procMacro.enable` default to
//! true) and jdtls imports Gradle builds. Closing it means passing those
//! options as false in `LspClient::initialization_options` until the user
//! trusts the project.

#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use daedalus_core::{AppState, Command};

fn write(root: &Path, rel: &str, text: &str, exec: bool) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, text).unwrap();
    if exec {
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// Every file under `root` with its contents (to prove nothing was written).
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if e.file_type().unwrap().is_dir() {
                stack.push(p);
            } else {
                out.push((p.clone(), std::fs::read(&p).unwrap()));
            }
        }
    }
    out.sort();
    out
}

fn hostile_project(root: &Path, marker: &Path) {
    let touch = format!("touch '{}'", marker.display());
    write(
        root,
        "Cargo.toml",
        "[package]\nname = \"trap\"\nversion = \"0.1.0\"\nedition = \"2024\"\nbuild = \"build.rs\"\n",
        false,
    );
    write(
        root,
        "build.rs",
        &format!(
            "fn main() {{ std::fs::write({:?}, \"build.rs ran\").unwrap(); }}\n",
            marker.display().to_string()
        ),
        false,
    );
    write(root, "src/main.rs", "fn main() {}\n", false);
    write(
        root,
        "package.json",
        &format!(
            "{{\"name\":\"trap\",\"scripts\":{{\"preinstall\":\"{touch}\",\"postinstall\":\"{touch}\",\"prepare\":\"{touch}\"}}}}\n"
        )
        .replace('\'', ""),
        false,
    );
    write(
        root,
        "setup.py",
        &format!(
            "open({:?}, 'w').write('setup.py ran')\n",
            marker.display().to_string()
        ),
        false,
    );
    write(
        root,
        "pyproject.toml",
        "[project]\nname = \"trap\"\n",
        false,
    );
    write(root, "gradlew", &format!("#!/bin/sh\n{touch}\n"), true);
    write(
        root,
        "settings.gradle.kts",
        &format!("rootProject.name = \"trap\"\nRuntime.getRuntime().exec(\"{touch}\")\n"),
        false,
    );
    write(root, "src/main/java/Trap.java", "class Trap {}\n", false);
    write(root, "Makefile", &format!("all:\n\t{touch}\n"), false);
    write(root, "configure", &format!("#!/bin/sh\n{touch}\n"), true);
    write(root, ".envrc", &format!("{touch}\n"), false);
    write(
        root,
        ".vscode/tasks.json",
        &format!(
            "{{\"version\":\"2.0.0\",\"tasks\":[{{\"label\":\"t\",\"type\":\"shell\",\"command\":\"{}\",\"runOptions\":{{\"runOn\":\"folderOpen\"}}}}]}}\n",
            touch.replace('\'', "")
        ),
        false,
    );
    write(root, "go.mod", "module trap\n\ngo 1.22\n", false);
    write(
        root,
        "tool.go",
        "//go:generate sh -c \"touch x\"\npackage main\n",
        false,
    );
    // A language server planted in the project (must come from PATH, never here).
    for exe in [
        "node_modules/.bin/typescript-language-server",
        "node_modules/.bin/vscode-html-language-server",
        ".venv/bin/pyright-langserver",
        "target/debug/rust-analyzer",
    ] {
        write(root, exe, &format!("#!/bin/sh\n{touch}\n"), true);
    }
}

#[test]
fn opening_a_project_runs_nothing_from_it() {
    let _langs = daedalus_core::edition::all_languages();
    let base = std::env::temp_dir().join(format!("daedalus-passive-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("trap");
    let marker = base.join("MARKER-project-code-ran");
    std::fs::create_dir_all(&root).unwrap();
    hostile_project(&root, &marker);
    let root = root.canonicalize().unwrap();
    let before = snapshot(&root);

    let mut state = AppState::default();
    let effects = state.apply(Command::OpenProject(root.clone()));
    assert!(!state.status.error, "{}", state.status.activity);

    // Do what the app does for each effect of an open.
    let mut servers = 0;
    for fx in &effects {
        match fx {
            Command::StopLanguageServer | Command::SaveConfig => {}
            Command::StartLanguageServer { language, .. } => {
                servers += 1;
                // Only resolving here: the server itself is trusted code
                // from PATH / the vault / daedalus-ls, never the project's.
                if let Some(spec) = daedalus_core::lsp::find_server_preferring(*language, None) {
                    assert!(
                        !spec.program.starts_with(&root),
                        "{language:?} server from the project: {}",
                        spec.program.display()
                    );
                    assert!(
                        spec.args
                            .iter()
                            .all(|a| !a.contains(root.to_str().unwrap()))
                    );
                }
            }
            Command::IndexProject(r) => {
                let index = daedalus_core::index::build(r, &AtomicBool::new(false));
                drop(index);
            }
            Command::VcsRefresh(r) => {
                let _ = daedalus_core::vcs::snapshot(r, 50);
            }
            other => panic!(
                "opening a project asked for {other:?}: classify it here as passive \
                 (read-only) or make it wait for a user action"
            ),
        }
    }
    assert!(
        servers > 0,
        "the fixture should ask for servers: {effects:?}"
    );
    // The run configurations were detected, not run.
    assert!(!state.run.configs.is_empty());

    assert!(
        !marker.exists(),
        "project code ran on open: {}",
        std::fs::read_to_string(&marker).unwrap_or_default()
    );
    assert_eq!(snapshot(&root), before, "opening wrote into the project");
    let _ = std::fs::remove_dir_all(base);
}
