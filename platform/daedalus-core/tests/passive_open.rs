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
//! the vault / daedalus-ls, never the project), not started. By default
//! (Daedalus LS 2.0) the only server is the bundled `daedalus-ls`. Behind
//! Settings › Language Servers › Advanced ("Use a server already on
//! PATH") rust-analyzer may start; it is then told not to run `build.rs`,
//! proc macros or `cargo check` (v6 bug #2), both in `initialize` and when
//! it asks for its `workspace/configuration`.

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
                // Default settings: Daedalus LS only, whatever is installed.
                let order = daedalus_core::server_registry::ordered(*language, None, false);
                assert_eq!(
                    order.iter().map(|c| c.exe).collect::<Vec<_>>(),
                    vec![daedalus_core::server_registry::BUILTIN_EXE],
                    "{language:?}"
                );
                if let Some(spec) = daedalus_core::lsp::find_server_preferring(
                    *language,
                    state.config.lsp.preferred_for(*language),
                    state.config.lsp.use_path_servers,
                ) {
                    let name = spec.program.file_name().unwrap().to_string_lossy();
                    assert!(
                        name.contains("-ls") || name.starts_with("daedalus"),
                        "{name}"
                    );
                }
                // Only resolving here: the server itself is trusted code
                // from PATH / the vault / daedalus-ls, never the project's.
                if let Some(spec) =
                    daedalus_core::lsp::find_server_preferring(*language, None, true)
                {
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

/// The opt-in PATH server for Rust (rust-analyzer) is told, at start and
/// when it asks again, not to run build scripts, proc macros or checks.
#[test]
fn rust_analyzer_never_runs_build_scripts() {
    use daedalus_core::lsp::{LspClient, LspEvent};
    use serde_json::json;
    let _langs = daedalus_core::edition::all_languages();
    assert!(
        !daedalus_core::config::Config::default()
            .lsp
            .use_path_servers
    );
    let mut c = LspClient::new(daedalus_core::Language::Rust, Path::new("/p"));
    let init = c.initialize(1);
    let opts = &init["params"]["initializationOptions"];
    assert_eq!(
        opts["cargo"]["buildScripts"]["enable"],
        json!(false),
        "{opts}"
    );
    assert_eq!(opts["procMacro"]["enable"], json!(false), "{opts}");
    assert_eq!(opts["checkOnSave"], json!(false), "{opts}");
    let ev = c.handle(
        json!({"jsonrpc": "2.0", "id": 9, "method": "workspace/configuration",
        "params": {"items": [{"section": "rust-analyzer"}]}}),
    );
    let LspEvent::Send(reply) = &ev[0] else {
        panic!("{ev:?}")
    };
    let ra = &reply["result"][0];
    assert_eq!(
        ra["cargo"]["buildScripts"]["enable"],
        json!(false),
        "{reply}"
    );
    assert_eq!(ra["procMacro"]["enable"], json!(false), "{reply}");
    assert_eq!(ra["checkOnSave"], json!(false), "{reply}");
}
