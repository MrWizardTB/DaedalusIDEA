//! Every New Project starter is created in a temp dir through the real
//! wizard path (`new_project::create`: files, sample tests, `run.toml`,
//! `.gitignore`), then its run and test configurations are started when
//! their toolchain is on `PATH`. Missing toolchains are skipped.
//!
//! - `starters_run_offline` (in the gates): only starters that need no
//!   download (no dependency manifest), with Cargo and Go held offline.
//! - `starters_run_all` (`--ignored`): every starter whose toolchain is
//!   here, network allowed; prints a table of what ran.
//!
//! A server (`http.server`, `php -S`, `npm start`, …) passes when it is
//! still running after a few seconds; it is then stopped with its process
//! group.
#![cfg(unix)]

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daedalus_services::lsp::{tool_command, which};
use daedalus_services::new_project::{ProjectSpec, Template, create};
use daedalus_services::run::{RunFile, split_args};
use daedalus_services::starters::Starter;

/// Files that mean the build downloads dependencies.
const MANIFESTS: &[&str] = &[
    "package.json",
    "composer.json",
    "pom.xml",
    "build.gradle",
    "build.gradle.kts",
    "requirements.txt",
    "Package.swift",
    "pubspec.yaml",
    "mix.exs",
    "shard.yml",
    "dub.json",
    "dub.sdl",
    "gleam.toml",
    "deps.edn",
    "project.clj",
    "nimble",
    "v.mod",
    "Gemfile.lock",
];

fn needs_network(files: &[(PathBuf, String)]) -> bool {
    files.iter().any(|(p, text)| {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("");
        MANIFESTS.contains(&name)
            || matches!(ext, "cabal" | "csproj" | "fsproj" | "nimble" | "opam")
            || name == "dune-project"
            || name == "Cargo.toml"
                && text.split("[dependencies]").nth(1).is_some_and(|d| {
                    d.trim_start()
                        .lines()
                        .next()
                        .is_some_and(|l| !l.starts_with('['))
                })
            || name == "go.mod" && text.contains("require")
            || name == "pyproject.toml" && text.contains("dependencies = [\"")
    })
}

fn is_server(cmd: &str) -> bool {
    [
        "http.server",
        " -S ",
        "spring-boot:run",
        "npm start",
        "npm run dev",
        "uvicorn",
        "flask run",
    ]
    .iter()
    .any(|s| cmd.contains(s))
}

const SHELL_BUILTINS: &[&str] = &[
    "cd", "mkdir", "echo", "command", "test", "[", "true", "false", "export", "rm", "cp", "mv",
    "cat", "exit",
];

/// Programs (or subcommands) that fetch packages.
const DOWNLOADERS: &[&str] = &[
    "npx", "npm", "pnpm", "yarn", "bun", "pip", "pip3", "uv", "uvx", "bundle", "gem", "composer",
    "curl", "wget", "mvn", "gradle", "dotnet", "init", "install", "get", "deps.get", "pub",
];

/// Starters that open a window (they never exit on their own).
fn opens_a_window(files: &[(PathBuf, String)]) -> bool {
    files.iter().any(|(_, t)| {
        [
            "import tkinter",
            "from tkinter",
            "love.load",
            "javafx.application",
            "SwiftUI",
            "package:flutter/",
        ]
        .iter()
        .any(|k| t.contains(k))
    })
}

/// What a starter's files need that its run line does not name: a cross
/// compiler from a CMake toolchain file, or an SDK found through
/// `$ENV{...}` (Pico SDK, ESP-IDF).
fn missing_toolchain(files: &[(PathBuf, String)]) -> Option<String> {
    for (_, text) in files {
        for cc in [
            "arm-none-eabi-gcc",
            "riscv32-esp-elf-gcc",
            "xtensa-esp32-elf-gcc",
        ] {
            if text.contains(cc) && which(cc).is_none() {
                return Some(format!("{cc} not on PATH"));
            }
        }
        let mut rest = text.as_str();
        while let Some(i) = rest.find("$ENV{") {
            rest = &rest[i + 5..];
            let var = rest.split('}').next().unwrap_or_default();
            if std::env::var_os(var).is_none() {
                return Some(format!("{var} is not set"));
            }
        }
    }
    None
}

enum Outcome {
    Ok(&'static str),
    Skipped(String),
    Failed(String),
}

/// Start `cmd` in `dir` (words, no shell, as the Run window does).
/// Programs that need a running server, cluster or daemon.
const SERVER_CLIENTS: &[&str] = &["psql", "mysql", "kubectl", "docker", "podman"];

fn run(dir: &Path, cmd: &str, offline: bool) -> Outcome {
    let Ok(words) = split_args(cmd) else {
        return Outcome::Failed(format!("cannot split {cmd:?}"));
    };
    let Some(prog) = words.first() else {
        return Outcome::Failed("empty command".into());
    };
    // `sh -c "a && b"`: every program of the line must be here.
    let programs: Vec<String> = if matches!(prog.as_str(), "sh" | "bash")
        && words.get(1).is_some_and(|w| w == "-c")
    {
        words
            .get(2)
            .map(|line| {
                line.split(['&', '|', ';'])
                    .filter_map(|part| part.split_whitespace().next())
                    .filter(|w| !SHELL_BUILTINS.contains(w) && !w.contains('/') && !w.contains('='))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    // `cmake -G Ninja` runs ninja.
    let generator_ninja = cmd.contains("-G Ninja") || cmd.contains("-GNinja");
    for p in programs
        .iter()
        .map(String::as_str)
        .chain(generator_ninja.then_some("ninja"))
    {
        if which(p).is_none() {
            return Outcome::Skipped(format!("{p} not on PATH"));
        }
    }
    // Database clients, kubectl and Docker talk to a server, cluster or
    // daemon: having the program is not enough (CI machines have the
    // clients but nothing running), so these only run by hand.
    if let Some(n) = std::iter::once(prog.as_str())
        .chain(programs.iter().map(String::as_str))
        .find(|p| SERVER_CLIENTS.contains(p))
    {
        return Outcome::Skipped(format!("{n} needs a running server"));
    }
    if offline
        && let Some(n) = words
            .iter()
            .chain(&programs)
            .find(|w| DOWNLOADERS.contains(&w.as_str()))
    {
        return Outcome::Skipped(format!("{n} downloads (offline run)"));
    }
    if prog.contains('/') {
        // vendor/bin/phpunit and the like: made by an install step.
        if !dir.join(prog).exists() {
            return Outcome::Skipped(format!("{prog} is installed by the build tool"));
        }
    } else if which(prog).is_none() {
        return Outcome::Skipped(format!("{prog} not on PATH"));
    }
    let log = dir.join(".starter-test.log");
    let Ok(out) = std::fs::File::create(&log) else {
        return Outcome::Failed("cannot write the log".into());
    };
    let Ok(err) = out.try_clone() else {
        return Outcome::Failed("cannot write the log".into());
    };
    let mut c = tool_command(prog);
    c.args(&words[1..])
        .current_dir(dir)
        .stdin(std::process::Stdio::null())
        .stdout(out)
        .stderr(err)
        .process_group(0);
    if offline {
        c.env("CARGO_NET_OFFLINE", "true")
            .env("GOPROXY", "off")
            .env("GOFLAGS", "-mod=mod");
    }
    // Keep build output inside the temp project.
    c.env("CARGO_TARGET_DIR", dir.join("target"));
    let mut child = match c.spawn() {
        Ok(ch) => ch,
        Err(e) => return Outcome::Failed(format!("cannot start {prog}: {e}")),
    };
    let server = is_server(cmd);
    let limit = Duration::from_secs(if server { 6 } else { 240 });
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break Some(s),
            Ok(None) if start.elapsed() < limit => std::thread::sleep(Duration::from_millis(100)),
            _ => break None,
        }
    };
    let log_text = || {
        let t = std::fs::read_to_string(&log).unwrap_or_default();
        let tail: Vec<&str> = t.lines().rev().take(15).collect();
        tail.into_iter().rev().collect::<Vec<_>>().join("\n")
    };
    match status {
        Some(s) if s.success() => Outcome::Ok("exit 0"),
        // A fixed port (http.server 8000) another program on this machine holds.
        Some(_) if server && log_text().contains("in use") => {
            Outcome::Skipped("its port is taken on this machine".into())
        }
        Some(s) => Outcome::Failed(format!("{cmd}: {s}\n{}", log_text())),
        None => {
            // The whole group (npm → node …), then the child itself.
            let _ = tool_command("kill")
                .args(["-s", "KILL", "--", &format!("-{}", child.id())])
                .status();
            let _ = child.kill();
            let _ = child.wait();
            if server {
                Outcome::Ok("server still running")
            } else {
                Outcome::Failed(format!("{cmd}: timed out\n{}", log_text()))
            }
        }
    }
}

fn check(starters: impl Fn(&Starter, &[(PathBuf, String)]) -> bool, offline: bool) {
    let _langs = daedalus_services::edition::all_languages();
    let root = std::env::temp_dir().join(format!(
        "daedalus-starters-{}-{}",
        std::process::id(),
        offline
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let mut failed = Vec::new();
    let mut ran = 0;
    for t in Template::all() {
        let Some(st) = t.starter() else { continue };
        let mut spec = ProjectSpec::new(t, &root);
        spec.sample_tests = true;
        spec.git_init = true;
        let files = daedalus_services::new_project::generate(&spec);
        if !starters(st, &files) {
            continue;
        }
        if opens_a_window(&files) {
            eprintln!("skipped  {:<34} opens a window", st.title);
            continue;
        }
        if let Some(why) = missing_toolchain(&files) {
            eprintln!("skipped  {:<34} {why}", st.title);
            continue;
        }
        let dir = match create(&spec, |_| {}) {
            Ok(d) => d,
            Err(e) => {
                failed.push(format!("{}: create: {e}", st.title));
                continue;
            }
        };
        assert!(
            dir.join(".gitignore").is_file(),
            "{}: no .gitignore",
            st.title
        );
        let cmds: Vec<String> = match std::fs::read_to_string(dir.join(".daedalus/run.toml")) {
            Ok(text) => match toml::from_str::<RunFile>(&text) {
                Ok(f) => f.configs.into_iter().map(|c| c.command).collect(),
                Err(e) => {
                    failed.push(format!("{}: run.toml: {e}", st.title));
                    continue;
                }
            },
            // npm starters: the IDE detects the script.
            Err(_) => vec!["npm install".into()],
        };
        for cmd in cmds {
            let t0 = Instant::now();
            match run(&dir, &cmd, offline) {
                Outcome::Ok(how) => {
                    ran += 1;
                    let secs = t0.elapsed().as_secs_f32();
                    eprintln!("ran      {:<34} {cmd} ({how}, {secs:.1} s)", st.title);
                }
                Outcome::Skipped(why) => eprintln!("skipped  {:<34} {why}", st.title),
                Outcome::Failed(e) => {
                    eprintln!("FAILED   {:<34} {e}", st.title);
                    failed.push(format!("{}: {e}", st.title));
                }
            }
        }
    }
    eprintln!("{ran} command(s) ran");
    let _ = std::fs::remove_dir_all(&root);
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}

#[test]
fn starters_run_offline() {
    check(|_, files| !needs_network(files), true);
}

#[test]
#[ignore = "slow, downloads dependencies: cargo test -p daedalus-services --test starters_run -- --ignored"]
fn starters_run_all() {
    check(|_, _| true, false);
}
