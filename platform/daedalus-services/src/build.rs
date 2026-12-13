//! Build › Build Project, Rebuild Project and Clean Project: the project's
//! own build tool, picked from its build files, run in the Run console.
//!
//! | Tool   | Build                       | Clean            |
//! |--------|-----------------------------|------------------|
//! | Cargo  | `cargo build` (+ build args) | `cargo clean`    |
//! | Gradle | `gradle assemble`           | `gradle clean`   |
//! | Maven  | `mvn -B compile`            | `mvn -B clean`   |
//! | Go     | `go build ./...`            | `go clean ./...` |
//! | npm    | `npm run build`             | `npm run clean`  |
//! | uv     | `uv build` (or `uv sync`)   | (none)           |
//!
//! npm projects use pnpm, Yarn or Bun instead when their lock file says so.
//! Every other edition gets its own tools too, from [`OTHER_TOOLS`]:
//! PlatformIO, CMake, Meson and Make (C/C++), .NET (C#/F#), Composer (PHP),
//! Zig, Stack and Cabal (Haskell), Mix (Elixir), rebar3 (Erlang), Dune
//! (OCaml), Leiningen (Clojure), sbt (Scala), SwiftPM, Flutter and Dart,
//! Rake and Bundler (Ruby), LuaRocks and LÖVE (Lua), Docker, Docker Compose
//! and Terraform (DevOps).
//!
//! Rebuild is Clean then Build. Gradle and Maven use the project's wrapper
//! like run configurations do.

use std::path::Path;

use crate::config::Config;
use crate::run::{Launch, RunInput, RunKind, wrapper_or};

/// What the Build menu asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BuildAction {
    Build,
    Rebuild,
    Clean,
}

impl BuildAction {
    pub fn title(self) -> &'static str {
        match self {
            Self::Build => "Build Project",
            Self::Rebuild => "Rebuild Project",
            Self::Clean => "Clean Project",
        }
    }
}

/// Build files, in the order they are looked for.
const BUILD_FILES: &[(&str, RunKind)] = &[
    ("Cargo.toml", RunKind::Cargo),
    ("build.gradle.kts", RunKind::Gradle),
    ("build.gradle", RunKind::Gradle),
    ("settings.gradle.kts", RunKind::Gradle),
    ("settings.gradle", RunKind::Gradle),
    ("pom.xml", RunKind::Maven),
    ("go.mod", RunKind::Go),
    ("package.json", RunKind::Npm),
    ("pyproject.toml", RunKind::Uv),
];

/// The project's build tool: the first build file found at its root whose
/// tool belongs to this edition.
pub fn detect(root: &Path) -> Option<RunKind> {
    BUILD_FILES
        .iter()
        .find(|(file, kind)| kind.in_edition() && root.join(file).is_file())
        .map(|(_, kind)| *kind)
}

/// The processes `action` runs, one after another (stop at the first
/// failure).
///
/// # Errors
///
/// When the project has no build file this edition knows, or its tool has
/// no such step (an npm project without a `build`/`clean` script, Clean
/// with uv).
pub fn steps(root: &Path, action: BuildAction, config: &Config) -> Result<Vec<Launch>, String> {
    let Some(kind) = detect(root) else {
        if let Some(tool) = detect_other(root) {
            return other_steps(root, tool, action);
        }
        let mut files: Vec<&str> = BUILD_FILES
            .iter()
            .filter(|(_, k)| k.in_edition())
            .map(|(f, _)| *f)
            .collect();
        files.extend(
            OTHER_TOOLS
                .iter()
                .filter(|t| t.in_edition())
                .map(|t| t.marker),
        );
        files.dedup();
        return Err(if files.is_empty() {
            "This edition has no build step: run files with Run Current File".to_owned()
        } else {
            format!("No build file at the project root ({})", files.join(", "))
        });
    };
    Ok(match action {
        BuildAction::Build => vec![step(root, kind, Phase::Build, config)?],
        BuildAction::Clean => vec![step(root, kind, Phase::Clean, config)?],
        BuildAction::Rebuild => vec![
            step(root, kind, Phase::Clean, config)?,
            step(root, kind, Phase::Build, config)?,
        ],
    })
}

/// A build tool with no run configuration of its own: found by a file (or,
/// when `marker` starts with `*.`, any file with that extension) at the
/// project root, offered in the editions that have one of `languages`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OtherTool {
    pub name: &'static str,
    pub marker: &'static str,
    languages: &'static [&'static str],
}

impl OtherTool {
    fn in_edition(&self) -> bool {
        self.languages
            .iter()
            .any(|l| crate::edition::offers_language(l))
    }

    fn found_in(&self, root: &Path) -> bool {
        match self.marker.strip_prefix("*.") {
            Some(ext) => std::fs::read_dir(root).is_ok_and(|rd| {
                rd.flatten()
                    .any(|e| e.path().extension().is_some_and(|x| x == ext) && e.path().is_file())
            }),
            None => root.join(self.marker).is_file(),
        }
    }
}

const C: &[&str] = &["C", "C++"];

/// Looked for in this order, after the run-configuration tools above.
pub const OTHER_TOOLS: &[OtherTool] = &[
    OtherTool {
        name: "PlatformIO",
        marker: "platformio.ini",
        languages: C,
    },
    OtherTool {
        name: "CMake",
        marker: "CMakeLists.txt",
        languages: C,
    },
    OtherTool {
        name: "Meson",
        marker: "meson.build",
        languages: C,
    },
    OtherTool {
        name: "Make",
        marker: "Makefile",
        languages: &["C", "C++", "Shell Script"],
    },
    OtherTool {
        name: ".NET",
        marker: "*.sln",
        languages: &["C#", "F#"],
    },
    OtherTool {
        name: ".NET",
        marker: "*.csproj",
        languages: &["C#"],
    },
    OtherTool {
        name: ".NET",
        marker: "*.fsproj",
        languages: &["F#"],
    },
    OtherTool {
        name: "Composer",
        marker: "composer.json",
        languages: &["PHP"],
    },
    OtherTool {
        name: "Zig",
        marker: "build.zig",
        languages: &["Zig"],
    },
    OtherTool {
        name: "Stack",
        marker: "stack.yaml",
        languages: &["Haskell"],
    },
    OtherTool {
        name: "Cabal",
        marker: "cabal.project",
        languages: &["Haskell"],
    },
    OtherTool {
        name: "Cabal",
        marker: "*.cabal",
        languages: &["Haskell"],
    },
    OtherTool {
        name: "Mix",
        marker: "mix.exs",
        languages: &["Elixir"],
    },
    OtherTool {
        name: "rebar3",
        marker: "rebar.config",
        languages: &["Erlang"],
    },
    OtherTool {
        name: "Dune",
        marker: "dune-project",
        languages: &["OCaml"],
    },
    OtherTool {
        name: "Leiningen",
        marker: "project.clj",
        languages: &["Clojure"],
    },
    OtherTool {
        name: "sbt",
        marker: "build.sbt",
        languages: &["Scala"],
    },
    OtherTool {
        name: "SwiftPM",
        marker: "Package.swift",
        languages: &["Swift"],
    },
    OtherTool {
        name: "Flutter",
        marker: "pubspec.yaml",
        languages: &["Dart"],
    },
    OtherTool {
        name: "Rake",
        marker: "Rakefile",
        languages: &["Ruby"],
    },
    OtherTool {
        name: "Bundler",
        marker: "Gemfile",
        languages: &["Ruby"],
    },
    OtherTool {
        name: "LuaRocks",
        marker: "*.rockspec",
        languages: &["Lua", "Fennel"],
    },
    OtherTool {
        name: "LÖVE",
        marker: "main.lua",
        languages: &["Lua"],
    },
    OtherTool {
        name: "Docker Compose",
        marker: "compose.yaml",
        languages: &["Dockerfile"],
    },
    OtherTool {
        name: "Docker Compose",
        marker: "docker-compose.yml",
        languages: &["Dockerfile"],
    },
    OtherTool {
        name: "Docker",
        marker: "Dockerfile",
        languages: &["Dockerfile"],
    },
    OtherTool {
        name: "Terraform",
        marker: "main.tf",
        languages: &["Terraform"],
    },
];

/// The first [`OTHER_TOOLS`] entry this edition offers and the project has.
pub fn detect_other(root: &Path) -> Option<OtherTool> {
    OTHER_TOOLS
        .iter()
        .find(|t| t.in_edition() && t.found_in(root))
        .copied()
}

fn other_steps(root: &Path, tool: OtherTool, action: BuildAction) -> Result<Vec<Launch>, String> {
    let mut out = Vec::new();
    if action != BuildAction::Build {
        for (program, args) in other_commands(root, tool, Phase::Clean)? {
            out.push(other_launch(root, tool, "Clean", program, args));
        }
    }
    if action != BuildAction::Clean {
        for (program, args) in other_commands(root, tool, Phase::Build)? {
            out.push(other_launch(root, tool, "Build", program, args));
        }
    }
    Ok(out)
}

fn other_launch(
    root: &Path,
    tool: OtherTool,
    what: &str,
    program: String,
    args: Vec<String>,
) -> Launch {
    Launch {
        name: format!("{what} ({})", tool.name),
        program,
        args,
        cwd: root.to_path_buf(),
        env: vec![("NO_COLOR".into(), "1".into())],
        input: RunInput::Pipes,
    }
}

type Cmd = (String, Vec<String>);

/// The commands for one phase of `tool`, run in order.
fn other_commands(root: &Path, tool: OtherTool, phase: Phase) -> Result<Vec<Cmd>, String> {
    let cmd = |p: &str, a: &[&str]| (p.to_owned(), a.iter().map(|s| (*s).to_owned()).collect());
    let clean = phase == Phase::Clean;
    let none = |hint: &str| Err(format!("{} has no clean step: {hint}", tool.name));
    Ok(match (tool.name, clean) {
        ("PlatformIO", false) => vec![cmd("pio", &["run"])],
        ("PlatformIO", true) => vec![cmd("pio", &["run", "--target", "clean"])],
        ("CMake", false) => vec![
            cmd(
                "cmake",
                &[
                    "-S",
                    ".",
                    "-B",
                    "build",
                    "-DCMAKE_EXPORT_COMPILE_COMMANDS=ON",
                ],
            ),
            cmd("cmake", &["--build", "build"]),
        ],
        ("CMake", true) => {
            if !root.join("build").is_dir() {
                return Err("Nothing to clean: there is no build/ folder yet".into());
            }
            vec![cmd("cmake", &["--build", "build", "--target", "clean"])]
        }
        ("Meson", false) => {
            let mut v = Vec::new();
            if !root.join("builddir").is_dir() {
                v.push(cmd("meson", &["setup", "builddir"]));
            }
            v.push(cmd("meson", &["compile", "-C", "builddir"]));
            v
        }
        ("Meson", true) => {
            if !root.join("builddir").is_dir() {
                return Err("Nothing to clean: there is no builddir/ yet".into());
            }
            vec![cmd("meson", &["compile", "-C", "builddir", "--clean"])]
        }
        ("Make", false) => vec![cmd("make", &[])],
        ("Make", true) => vec![cmd("make", &["clean"])],
        (".NET", false) => vec![cmd("dotnet", &["build", "--nologo"])],
        (".NET", true) => vec![cmd("dotnet", &["clean", "--nologo"])],
        ("Composer", false) => vec![cmd(
            "composer",
            &["install", "--no-interaction", "--no-ansi"],
        )],
        ("Composer", true) => return none("delete vendor/ to start over"),
        ("Zig", false) => vec![cmd("zig", &["build"])],
        ("Zig", true) => return none("delete zig-out/ and .zig-cache/ to start over"),
        ("Stack", false) => vec![cmd("stack", &["build"])],
        ("Stack", true) => vec![cmd("stack", &["clean"])],
        ("Cabal", false) => vec![cmd("cabal", &["build"])],
        ("Cabal", true) => vec![cmd("cabal", &["clean"])],
        ("Mix", false) => vec![cmd("mix", &["compile"])],
        ("Mix", true) => vec![cmd("mix", &["clean"])],
        ("rebar3", false) => vec![cmd("rebar3", &["compile"])],
        ("rebar3", true) => vec![cmd("rebar3", &["clean"])],
        ("Dune", false) => vec![cmd("dune", &["build"])],
        ("Dune", true) => vec![cmd("dune", &["clean"])],
        ("Leiningen", false) => vec![cmd("lein", &["compile"])],
        ("Leiningen", true) => vec![cmd("lein", &["clean"])],
        ("sbt", false) => vec![cmd("sbt", &["-batch", "compile"])],
        ("sbt", true) => vec![cmd("sbt", &["-batch", "clean"])],
        ("SwiftPM", false) => vec![cmd("swift", &["build"])],
        ("SwiftPM", true) => vec![cmd("swift", &["package", "clean"])],
        ("Flutter", _) => return dart_commands(root, clean),
        ("Rake", false) => {
            if root.join("Gemfile").is_file() {
                vec![cmd("bundle", &["exec", "rake"])]
            } else {
                vec![cmd("rake", &[])]
            }
        }
        ("Rake", true) => vec![cmd("rake", &["clean"])],
        ("Bundler", false) => vec![cmd("bundle", &["install"])],
        ("Bundler", true) => return none("Ruby has nothing to clean without a Rakefile"),
        ("LuaRocks", false) => vec![cmd("luarocks", &["make", "--local"])],
        ("LuaRocks", true) => return none("remove the rock with luarocks remove"),
        ("LÖVE", false) => {
            let name = root
                .file_name()
                .map_or_else(|| "game".to_owned(), |n| n.to_string_lossy().into_owned());
            vec![
                cmd("mkdir", &["-p", "build"]),
                (
                    "zip".to_owned(),
                    [
                        "-9",
                        "-r",
                        "-q",
                        &format!("build/{name}.love"),
                        ".",
                        "-x",
                        ".git/*",
                        "build/*",
                    ]
                    .iter()
                    .map(|s| (*s).to_owned())
                    .collect(),
                ),
            ]
        }
        ("LÖVE", true) => return none("delete build/ to start over"),
        ("Docker Compose", false) => vec![cmd("docker", &["compose", "build"])],
        ("Docker Compose", true) => vec![cmd("docker", &["compose", "down", "--rmi", "local"])],
        ("Docker", false) => {
            let tag = root
                .file_name()
                .map_or_else(|| "app".to_owned(), |n| n.to_string_lossy().to_lowercase());
            vec![(
                "docker".to_owned(),
                vec!["build".into(), "-t".into(), tag, ".".into()],
            )]
        }
        ("Docker", true) => return none("remove the image with docker image rm"),
        ("Terraform", false) => vec![
            cmd("terraform", &["init", "-input=false", "-no-color"]),
            cmd("terraform", &["validate", "-no-color"]),
        ],
        ("Terraform", true) => return none("Terraform keeps no build output"),
        _ => return Err(format!("{} has no such step", tool.name)),
    })
}

/// Flutter apps build for the desktop they are on; plain Dart packages
/// compile their first `bin/` program.
fn dart_commands(root: &Path, clean: bool) -> Result<Vec<Cmd>, String> {
    let flutter = std::fs::read_to_string(root.join("pubspec.yaml"))
        .is_ok_and(|t| t.lines().any(|l| l.trim_start().starts_with("flutter:")));
    if flutter {
        let target = if cfg!(target_os = "macos") {
            "macos"
        } else if cfg!(windows) {
            "windows"
        } else {
            "linux"
        };
        let args = if clean {
            vec!["clean".to_owned()]
        } else {
            vec!["build".to_owned(), target.to_owned()]
        };
        return Ok(vec![("flutter".to_owned(), args)]);
    }
    if clean {
        return Err("Dart has no clean step: delete build/ to start over".into());
    }
    let mut bins: Vec<_> = std::fs::read_dir(root.join("bin"))
        .map_err(|_| "pubspec.yaml has no bin/ program to compile".to_owned())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "dart"))
        .collect();
    bins.sort();
    let main = bins.first().ok_or("bin/ has no .dart program to compile")?;
    let stem = main
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let rel = format!(
        "bin/{}",
        main.file_name().unwrap_or_default().to_string_lossy()
    );
    Ok(vec![
        ("dart".to_owned(), vec!["pub".into(), "get".into()]),
        (
            "dart".to_owned(),
            vec![
                "compile".into(),
                "exe".into(),
                rel,
                "-o".into(),
                format!("build/{stem}"),
            ],
        ),
    ])
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Build,
    Clean,
}

fn step(root: &Path, kind: RunKind, phase: Phase, config: &Config) -> Result<Launch, String> {
    let clean = phase == Phase::Clean;
    let mut env: Vec<(String, String)> = Vec::new();
    let owned = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let (program, args) = match kind {
        RunKind::Cargo => {
            env.push(("CARGO_TERM_COLOR".into(), "never".into()));
            if clean {
                ("cargo".to_owned(), owned(&["clean"]))
            } else {
                let mut a = owned(&["build", "--color", "never"]);
                a.extend(
                    config
                        .build
                        .cargo_args
                        .split_whitespace()
                        .map(str::to_owned),
                );
                ("cargo".to_owned(), a)
            }
        }
        RunKind::Gradle => {
            let mut a = owned(&[if clean { "clean" } else { "assemble" }, "--console=plain"]);
            if config.build.gradle_offline {
                a.push("--offline".into());
            }
            let tool = wrapper_or(root, config.build.gradle_use_wrapper, "gradlew", "gradle");
            (tool, a)
        }
        RunKind::Maven => (
            wrapper_or(root, true, "mvnw", "mvn"),
            owned(&["-B", if clean { "clean" } else { "compile" }]),
        ),
        RunKind::Go => (
            "go".to_owned(),
            owned(&[if clean { "clean" } else { "build" }, "./..."]),
        ),
        RunKind::Npm => {
            let script = if clean { "clean" } else { "build" };
            if !npm_has_script(root, script) {
                return Err(format!("package.json has no \"{script}\" script"));
            }
            env.push(("FORCE_COLOR".into(), "0".into()));
            (
                node_package_manager(root).to_owned(),
                owned(&["run", script]),
            )
        }
        RunKind::Uv => {
            if clean {
                return Err("uv has no clean step: delete dist/ to start over".into());
            }
            env.push(("NO_COLOR".into(), "1".into()));
            // A package builds its distributions; a plain project only
            // needs its environment in sync.
            let sub = if has_build_system(root) {
                "build"
            } else {
                "sync"
            };
            ("uv".to_owned(), owned(&[sub]))
        }
        RunKind::Shell => return Err("Shell commands have no build step".into()),
        RunKind::LiveEdit => return Err("Live Edit has no build step".into()),
    };
    let what = if clean { "Clean" } else { "Build" };
    Ok(Launch {
        name: format!("{what} ({})", kind.title()),
        program,
        args,
        cwd: root.to_path_buf(),
        env,
        input: RunInput::Pipes,
    })
}

/// npm, unless the project's lock file belongs to pnpm, Yarn or Bun.
fn node_package_manager(root: &Path) -> &'static str {
    [
        ("pnpm-lock.yaml", "pnpm"),
        ("yarn.lock", "yarn"),
        ("bun.lockb", "bun"),
        ("bun.lock", "bun"),
    ]
    .iter()
    .find(|(f, _)| root.join(f).is_file())
    .map_or("npm", |(_, tool)| tool)
}

fn npm_has_script(root: &Path, script: &str) -> bool {
    std::fs::read_to_string(root.join("package.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v.get("scripts")?.get(script).map(|_| ()))
        .is_some()
}

fn has_build_system(root: &Path) -> bool {
    std::fs::read_to_string(root.join("pyproject.toml"))
        .ok()
        .and_then(|t| t.parse::<toml::Table>().ok())
        .is_some_and(|t| t.contains_key("build-system"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(files: &[(&str, &str)]) -> tempdir::Dir {
        let d = tempdir::Dir::new();
        for (name, text) in files {
            std::fs::write(d.path().join(name), text).unwrap();
        }
        d
    }

    /// A temporary folder removed on drop.
    mod tempdir {
        pub struct Dir(std::path::PathBuf);
        impl Dir {
            pub fn new() -> Self {
                use std::sync::atomic::{AtomicU32, Ordering};
                static N: AtomicU32 = AtomicU32::new(0);
                let p = std::env::temp_dir().join(format!(
                    "daedalus-build-{}-{}",
                    std::process::id(),
                    N.fetch_add(1, Ordering::Relaxed)
                ));
                let _ = std::fs::remove_dir_all(&p);
                std::fs::create_dir_all(&p).unwrap();
                Self(p)
            }
            pub fn path(&self) -> &std::path::Path {
                &self.0
            }
        }
        impl Drop for Dir {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    fn lines(steps: &[Launch]) -> Vec<String> {
        steps
            .iter()
            .map(|l| format!("{} {}", l.program, l.args.join(" ")))
            .collect()
    }

    #[test]
    fn rebuild_is_clean_then_build_with_the_build_args() {
        if !RunKind::Cargo.in_edition() {
            return;
        }
        let p = project(&[("Cargo.toml", "[package]")]);
        let mut config = Config::default();
        config.build.cargo_args = "--release".into();
        let steps = steps(p.path(), BuildAction::Rebuild, &config).unwrap();
        assert_eq!(
            lines(&steps),
            ["cargo clean", "cargo build --color never --release"]
        );
        assert_eq!(steps[1].cwd, p.path());
        assert_eq!(steps[1].name, "Build (Cargo)");
    }

    #[test]
    fn missing_build_files_and_scripts_are_explained() {
        let empty = project(&[]);
        let e = steps(empty.path(), BuildAction::Build, &Config::default()).unwrap_err();
        assert!(e.starts_with("No build file"), "{e}");
        if RunKind::Npm.in_edition() {
            let p = project(&[("package.json", r#"{"scripts":{"build":"vite build"}}"#)]);
            assert_eq!(
                lines(&steps(p.path(), BuildAction::Build, &Config::default()).unwrap()),
                ["npm run build"]
            );
            let e = steps(p.path(), BuildAction::Clean, &Config::default()).unwrap_err();
            assert!(e.contains("\"clean\""), "{e}");
        }
    }

    #[test]
    fn every_edition_gets_its_own_build_tool() {
        type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a [&'a str]);
        let cases: &[Case] = &[
            (
                "cpp",
                &[("CMakeLists.txt", "")],
                &[
                    "cmake -S . -B build -DCMAKE_EXPORT_COMPILE_COMMANDS=ON",
                    "cmake --build build",
                ],
            ),
            ("cpp", &[("Makefile", "all:\n")], &["make "]),
            (
                "embedded",
                &[("platformio.ini", ""), ("CMakeLists.txt", "")],
                &["pio run"],
            ),
            ("cs", &[("app.csproj", "")], &["dotnet build --nologo"]),
            (
                "php",
                &[("composer.json", "{}")],
                &["composer install --no-interaction --no-ansi"],
            ),
            ("zig", &[("build.zig", "")], &["zig build"]),
            ("functional", &[("mix.exs", "")], &["mix compile"]),
            ("functional", &[("demo.cabal", "")], &["cabal build"]),
            (
                "scripting",
                &[("Rakefile", ""), ("Gemfile", "")],
                &["bundle exec rake"],
            ),
            ("mobile", &[("Package.swift", "")], &["swift build"]),
            (
                "devops",
                &[("Dockerfile", "FROM scratch")],
                &["docker build -t"],
            ),
            (
                "web",
                &[
                    ("package.json", r#"{"scripts":{"build":"vite build"}}"#),
                    ("pnpm-lock.yaml", ""),
                ],
                &["pnpm run build"],
            ),
        ];
        for (slug, files, want) in cases {
            let p = project(files);
            let got = crate::edition::as_edition(slug, || {
                lines(&steps(p.path(), BuildAction::Build, &Config::default()).unwrap())
            });
            assert_eq!(got.len(), want.len(), "{slug}: {got:?}");
            for (g, w) in got.iter().zip(want.iter()) {
                assert!(g.starts_with(w), "{slug}: {g} does not start with {w}");
            }
        }
    }

    #[test]
    fn tools_stay_in_their_editions() {
        let p = project(&[("CMakeLists.txt", "")]);
        let e = crate::edition::as_edition("rust", || {
            steps(p.path(), BuildAction::Build, &Config::default()).unwrap_err()
        });
        assert!(e.contains("Cargo.toml"), "{e}");
        let z = project(&[("build.zig", "")]);
        let e = crate::edition::as_edition("zig", || {
            steps(z.path(), BuildAction::Clean, &Config::default()).unwrap_err()
        });
        assert!(e.contains("zig-out"), "{e}");
    }
}
