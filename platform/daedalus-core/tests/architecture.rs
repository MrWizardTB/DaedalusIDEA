//! The layering, checked on every test run:
//!
//! ```text
//! daedalus-app ──► daedalus-ui ──► daedalus-core ──► daedalus-services ──► daedalus-lang
//!      └──────────────────────────────►┘ (effects)
//! ```
//!
//! - `daedalus-lang` depends on no other Daedalus crate and starts no
//!   process.
//! - `daedalus-services` never sees the application state or the UI.
//! - `daedalus-core` holds no UI code.
//! - `daedalus-ui` talks to `daedalus-core` only and never touches the
//!   file system, processes or the network itself: it renders state and
//!   pushes commands.
//! - The PSI crates (`lang/psi/*`: core, parser, index, resolve,
//!   inject, inspections, refactor) sit beside the language layer:
//!   `daedalus-psi-core` depends on no Daedalus crate (and on no parser or
//!   database), the others on `daedalus-lang` and each other at most; none
//!   sees core, services, the UI or egui.
//! - Every crate forbids `unsafe` through the workspace lints.

use std::path::{Path, PathBuf};

/// The workspace root (platform/daedalus-core/../..).
fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The folder of `krate`, from `[workspace.dependencies]` in the workspace
/// `Cargo.toml`, so the test follows the layout (platform/, lang/, …).
/// `krate` may carry a group prefix (`psi/daedalus-psi-core`); only the
/// last part is the crate name.
fn crate_dir(krate: &str) -> PathBuf {
    let name = krate.rsplit('/').next().unwrap();
    let ws: toml::Table = std::fs::read_to_string(workspace_root().join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let path = ws["workspace"]["dependencies"]
        .get(name)
        .and_then(|d| d.get("path"))
        .and_then(|p| p.as_str())
        .map(String::from)
        .or_else(|| (name == "daedalus-app").then(|| "platform/daedalus-app".to_string()))
        .unwrap_or_else(|| panic!("{name} is not a path dependency of the workspace"));
    workspace_root().join(path)
}

fn manifest(krate: &str) -> toml::Table {
    let text = std::fs::read_to_string(crate_dir(krate).join("Cargo.toml")).unwrap();
    text.parse().unwrap()
}

/// Normal (non-dev) dependency names of `krate`.
fn deps(krate: &str) -> Vec<String> {
    manifest(krate)
        .get("dependencies")
        .and_then(|d| d.as_table())
        .map(|t| t.keys().cloned().collect())
        .unwrap_or_default()
}

/// Source of `krate` with `#[cfg(test)]` modules cut off.
fn sources(krate: &str) -> Vec<(PathBuf, String)> {
    let mut out = Vec::new();
    let mut stack = vec![crate_dir(krate).join("src")];
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                let code = match text.find("#[cfg(test)]\nmod tests") {
                    Some(i) => text[..i].to_owned(),
                    None => text,
                };
                out.push((p, code));
            }
        }
    }
    out
}

fn assert_no_dep(krate: &str, banned: &[&str]) {
    for d in deps(krate) {
        assert!(
            !banned.contains(&d.as_str()),
            "{krate} must not depend on {d}"
        );
    }
}

fn assert_no_use(krate: &str, banned: &[&str]) {
    for (path, code) in sources(krate) {
        for (n, line) in code.lines().enumerate() {
            let line = line.trim_start();
            if line.starts_with("//") {
                continue;
            }
            for b in banned {
                assert!(
                    !line.contains(b),
                    "{}:{}: {krate} must not use `{b}`",
                    path.display(),
                    n + 1
                );
            }
        }
    }
}

const UI_LIBS: &[&str] = &["egui", "eframe", "resvg", "daedalus-ui", "daedalus-app"];

#[test]
fn language_layer_depends_on_nothing_above_it() {
    let mut banned = vec![
        "daedalus-services",
        "daedalus-core",
        "git2",
        "rusqlite",
        "lsp-types",
        "portable-pty",
    ];
    banned.extend(UI_LIBS);
    assert_no_dep("daedalus-lang", &banned);
    assert_no_use(
        "daedalus-lang",
        &[
            "std::process",
            "std::net",
            "daedalus_services",
            "daedalus_core",
        ],
    );
}

#[test]
fn service_layer_never_sees_state_or_ui() {
    let mut banned = vec!["daedalus-core"];
    banned.extend(UI_LIBS);
    assert_no_dep("daedalus-services", &banned);
    assert_no_use(
        "daedalus-services",
        &["daedalus_core", "AppState", "egui::"],
    );
}

#[test]
fn state_layer_holds_no_ui() {
    assert_no_dep("daedalus-core", UI_LIBS);
    assert_no_use("daedalus-core", &["egui::", "eframe::"]);
}

#[test]
fn ui_talks_to_core_only_and_has_no_side_effects() {
    let deps = deps("daedalus-ui");
    for lower in [
        "daedalus-lang",
        "daedalus-services",
        "git2",
        "rusqlite",
        "portable-pty",
    ] {
        assert!(
            !deps.iter().any(|d| d == lower),
            "daedalus-ui must not depend on {lower}"
        );
    }
    assert!(deps.iter().any(|d| d == "daedalus-core"));
    assert_no_use(
        "daedalus-ui",
        &[
            "std::fs",
            "std::process",
            "std::net",
            "File::create",
            "File::open",
            "daedalus_lang",
            "daedalus_services",
        ],
    );
}

const PSI_CRATES: [&str; 7] = [
    "psi/daedalus-psi-core",
    "psi/daedalus-psi-parser",
    "psi/daedalus-psi-index",
    "psi/daedalus-psi-resolve",
    "psi/daedalus-psi-inject",
    "psi/daedalus-psi-inspections",
    "psi/daedalus-psi-refactor",
];

#[test]
fn psi_crates_stay_below_core() {
    let mut banned = vec![
        "daedalus-services",
        "daedalus-core",
        "daedalus-history",
        "daedalus-intentions",
        "daedalus-academy",
        "git2",
        "lsp-types",
        "portable-pty",
    ];
    banned.extend(UI_LIBS);
    for k in PSI_CRATES {
        assert_no_dep(k, &banned);
        assert_no_use(
            k,
            &[
                "std::process",
                "std::net",
                "daedalus_services",
                "daedalus_core",
                "egui::",
            ],
        );
    }
    // The data model needs no parser, database or other Daedalus crate.
    for d in deps("psi/daedalus-psi-core") {
        assert!(
            !d.starts_with("daedalus-") && d != "tree-sitter" && d != "rusqlite",
            "daedalus-psi-core must not depend on {d}"
        );
    }
}

#[test]
fn ai_layer_sits_below_the_state_and_has_no_ui() {
    let mut banned = vec!["daedalus-core"];
    banned.extend(UI_LIBS);
    assert_no_dep("ai/daedalus-ai", &banned);
    assert_no_use("ai/daedalus-ai", &["daedalus_core", "AppState", "egui::"]);
    // Child processes only through `lsp::tool_command`.
    assert_no_use("ai/daedalus-ai", &["Command::new"]);
    let m = manifest("ai/daedalus-ai");
    assert_eq!(
        m.get("lints")
            .and_then(|l| l.get("workspace"))
            .and_then(|w| w.as_bool()),
        Some(true)
    );
}

#[test]
fn every_crate_forbids_unsafe() {
    let ws: toml::Table = std::fs::read_to_string(workspace_root().join("Cargo.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let forbid = ws["workspace"]["lints"]["rust"]["unsafe_code"].as_str();
    assert_eq!(forbid, Some("forbid"));
    for k in [
        "daedalus-lang",
        "daedalus-services",
        "daedalus-core",
        "daedalus-ui",
        "daedalus-app",
    ]
    .into_iter()
    .chain(PSI_CRATES)
    {
        let m = manifest(k);
        assert_eq!(
            m.get("lints")
                .and_then(|l| l.get("workspace"))
                .and_then(|w| w.as_bool()),
            Some(true),
            "{k} must use the workspace lints"
        );
    }
}
