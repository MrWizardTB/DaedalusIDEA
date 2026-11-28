//! Getting language servers onto the machine: where the IDE looks for them
//! besides `PATH` (the project's `node_modules/.bin`, the IDE's own server
//! folder) and how it installs a missing one in the background with the
//! toolchain that ships it (npm or bun, pip in a private venv, rustup, go,
//! cargo). Nothing is installed globally: npm and pip packages go into the
//! IDE's folder (one npm folder per language, so Vue's TypeScript 6 and
//! the TypeScript 7 server never overwrite each other), so removing that
//! folder removes them.

use std::path::{Path, PathBuf};

use crate::language::Language;

/// How a language's server is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipe {
    /// npm packages, installed into the IDE's `node` folder.
    Npm(&'static [&'static str]),
    /// pip packages, installed into the IDE's private Python venv.
    Pip(&'static [&'static str]),
    /// `rustup component add …`.
    Rustup(&'static str),
    /// `go install …@latest`.
    Go(&'static str),
    /// `cargo install …`.
    Cargo(&'static [&'static str]),
    /// No automatic install; the text says what to do.
    Manual(&'static str),
}

/// The install recipe for `lang`'s server family.
pub fn recipe(lang: Language) -> Recipe {
    match lang.server_family() {
        Language::Rust => Recipe::Rustup("rust-analyzer"),
        Language::Python => Recipe::Pip(&["basedpyright"]),
        // TypeScript 7 is its own language server (`tsc --lsp --stdio`).
        Language::TypeScript => Recipe::Npm(&["typescript@7"]),
        Language::Go => Recipe::Go("golang.org/x/tools/gopls"),
        Language::Shell => Recipe::Npm(&["bash-language-server"]),
        Language::Json | Language::Html | Language::Css => {
            Recipe::Npm(&["vscode-langservers-extracted"])
        }
        // Version 2 runs on its own (version 3 needs a TypeScript plugin
        // host). Both load TypeScript's JavaScript API, which ends at 6.
        Language::Vue => Recipe::Npm(&["typescript@6", "@vue/language-server@2"]),
        Language::Svelte => Recipe::Npm(&["typescript@6", "svelte-language-server"]),
        Language::Toml => Recipe::Cargo(&["taplo-cli", "--locked", "--features", "lsp"]),
        Language::Kotlin => Recipe::Manual(
            "Download kotlin-language-server from its GitHub releases and put it on PATH.",
        ),
        Language::Java => Recipe::Manual("Install Eclipse JDT LS and put jdtls on PATH."),
        Language::Cpp => Recipe::Manual("Install clangd with your package manager."),
        Language::Markdown => {
            Recipe::Manual("Download marksman from its GitHub releases and put it on PATH.")
        }
        _ => Recipe::Manual(""),
    }
}

impl Recipe {
    pub fn is_automatic(self) -> bool {
        !matches!(self, Self::Manual(_))
    }

    /// The command, as a person would type it.
    pub fn describe(self) -> String {
        match self {
            Self::Npm(p) => format!("npm install {}", p.join(" ")),
            Self::Pip(p) => format!("pip install {}", p.join(" ")),
            Self::Rustup(c) => format!("rustup component add {c}"),
            Self::Go(m) => format!("go install {m}@latest"),
            Self::Cargo(a) => format!("cargo install {}", a.join(" ")),
            Self::Manual(t) => t.to_owned(),
        }
    }

    /// The tool the recipe needs, for "needs npm" messages.
    fn tool(self) -> &'static str {
        match self {
            Self::Npm(_) => "Node.js (npm or bun)",
            Self::Pip(_) => "Python 3",
            Self::Rustup(_) => "rustup",
            Self::Go(_) => "Go",
            Self::Cargo(_) => "cargo",
            Self::Manual(_) => "",
        }
    }
}

/// One program run of an install.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub cwd: Option<PathBuf>,
}

/// The IDE's own server folder: `$DAEDALUS_SERVERS_DIR`, else the user
/// data directory (`~/.local/share/daedalusIDEA/servers` on Linux).
pub fn managed_dir() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("DAEDALUS_SERVERS_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    let env = |k: &str| {
        std::env::var_os(k)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(target_os = "windows") {
        env("LOCALAPPDATA")
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library/Application Support"))
    } else {
        env("XDG_DATA_HOME").or_else(|| env("HOME").map(|h| h.join(".local/share")))
    }?;
    Some(base.join("daedalusIDEA").join("servers"))
}

fn venv_bin(venv: &Path) -> PathBuf {
    if cfg!(windows) {
        venv.join("Scripts")
    } else {
        venv.join("bin")
    }
}

/// The npm folder for `lang`'s servers inside `dir`.
pub fn npm_folder(dir: &Path, lang: Language) -> PathBuf {
    dir.join("npm")
        .join(lang.server_family().lsp_id(Path::new("")))
}

/// Where installed servers' programs end up inside `dir`.
pub fn bin_dirs_in(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir.join("npm"))
        .map(|rd| {
            rd.flatten()
                .map(|e| e.path().join("node_modules").join(".bin"))
                .collect()
        })
        .unwrap_or_default();
    out.sort();
    out.push(venv_bin(&dir.join("python")));
    out
}

/// Directories searched for servers besides `PATH` and the toolchains:
/// the project's own `node_modules/.bin` (its pinned TypeScript, ESLint…),
/// then the IDE's server folder.
pub fn search_dirs(project: Option<&Path>) -> Vec<PathBuf> {
    let mut out = Vec::new();
    if let Some(root) = project {
        out.push(root.join("node_modules").join(".bin"));
    }
    if let Some(dir) = managed_dir() {
        out.extend(bin_dirs_in(&dir));
    }
    out
}

/// TypeScript's `lib` folder with its JavaScript API (TypeScript 6 and
/// older), for servers that load it (Vue, Svelte, typescript-language-
/// server): the project's own first, else one installed by the IDE for
/// `lang`.
pub fn typescript_sdk(project: &Path, lang: Language) -> Option<PathBuf> {
    let mut places = vec![project.join("node_modules/typescript/lib")];
    if let Some(dir) = managed_dir() {
        places.push(npm_folder(&dir, lang).join("node_modules/typescript/lib"));
    }
    places
        .into_iter()
        .find(|p| p.join("typescript.js").is_file())
}

/// Major version of the npm package a program in `node_modules/.bin`
/// (or a global symlink to it) belongs to.
pub fn npm_package_major(program: &Path) -> Option<u64> {
    let real = program.canonicalize().ok()?;
    // …/<package>/bin/<exe> → …/<package>/package.json
    let pkg = real.parent()?.parent()?.join("package.json");
    let text = std::fs::read_to_string(pkg).ok()?;
    let v: serde_json::Value = serde_json::from_str(&text).ok()?;
    v.get("version")?.as_str()?.split('.').next()?.parse().ok()
}

/// The programs to run to install `recipe` into `dir`, located with
/// `locate` (PATH and toolchain folders). An error says what is missing.
pub fn plan(
    lang: Language,
    dir: &Path,
    locate: impl Fn(&str) -> Option<PathBuf>,
) -> Result<Vec<Step>, String> {
    let recipe = recipe(lang);
    let need = || format!("Installing needs {}, which was not found", recipe.tool());
    let strs = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    Ok(match recipe {
        Recipe::Npm(pkgs) => {
            let node = npm_folder(dir, lang);
            if let Some(npm) = locate("npm") {
                let mut args = strs(&[
                    "install",
                    "--prefix",
                    &node.to_string_lossy(),
                    "--no-fund",
                    "--no-audit",
                    "--loglevel=error",
                ]);
                args.extend(strs(pkgs));
                vec![Step {
                    program: npm,
                    args,
                    cwd: Some(node),
                }]
            } else if let Some(bun) = locate("bun") {
                let mut args = strs(&["add", "--cwd", &node.to_string_lossy()]);
                args.extend(strs(pkgs));
                vec![Step {
                    program: bun,
                    args,
                    cwd: Some(node),
                }]
            } else {
                return Err(need());
            }
        }
        Recipe::Pip(pkgs) => {
            let python = locate("python3")
                .or_else(|| locate("python"))
                .ok_or_else(need)?;
            let venv = dir.join("python");
            let mut steps = Vec::new();
            let venv_python = venv_bin(&venv).join(if cfg!(windows) {
                "python.exe"
            } else {
                "python"
            });
            if !venv_python.is_file() {
                steps.push(Step {
                    program: python,
                    args: strs(&["-m", "venv", &venv.to_string_lossy()]),
                    cwd: Some(dir.to_path_buf()),
                });
            }
            let mut args = strs(&["-m", "pip", "install", "--quiet", "--upgrade"]);
            args.extend(strs(pkgs));
            steps.push(Step {
                program: venv_python,
                args,
                cwd: Some(dir.to_path_buf()),
            });
            steps
        }
        Recipe::Rustup(component) => vec![Step {
            program: locate("rustup").ok_or_else(need)?,
            args: strs(&["component", "add", component]),
            cwd: None,
        }],
        Recipe::Go(module) => vec![Step {
            program: locate("go").ok_or_else(need)?,
            args: vec!["install".into(), format!("{module}@latest")],
            cwd: None,
        }],
        Recipe::Cargo(args) => {
            let mut a = vec!["install".to_owned()];
            a.extend(strs(args));
            vec![Step {
                program: locate("cargo").ok_or_else(need)?,
                args: a,
                cwd: None,
            }]
        }
        Recipe::Manual(text) => return Err(text.to_owned()),
    })
}

/// Run `steps` one after another; the last lines of a failing step's
/// output make the error.
pub fn run_steps(steps: &[Step]) -> Result<(), String> {
    for s in steps {
        if let Some(cwd) = &s.cwd {
            std::fs::create_dir_all(cwd).map_err(|e| format!("{}: {e}", cwd.display()))?;
        }
        let mut cmd = std::process::Command::new(&s.program);
        cmd.args(&s.args)
            .stdin(std::process::Stdio::null())
            .env("NO_UPDATE_NOTIFIER", "1")
            .env("PIP_DISABLE_PIP_VERSION_CHECK", "1");
        if let Some(cwd) = &s.cwd {
            cmd.current_dir(cwd);
        }
        let out = cmd
            .output()
            .map_err(|e| format!("{}: {e}", s.program.display()))?;
        if !out.status.success() {
            let text = String::from_utf8_lossy(&out.stderr).into_owned()
                + &String::from_utf8_lossy(&out.stdout);
            let tail: Vec<&str> = text
                .lines()
                .filter(|l| !l.trim().is_empty())
                .rev()
                .take(4)
                .collect();
            let tail: Vec<&str> = tail.into_iter().rev().collect();
            let name = s
                .program
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            return Err(format!("{name} failed: {}", tail.join(" · ")));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_languages_install_with_npm() {
        assert_eq!(
            recipe(Language::Scss),
            Recipe::Npm(&["vscode-langservers-extracted"])
        );
        assert_eq!(recipe(Language::Html), recipe(Language::Css));
        assert!(recipe(Language::Vue).is_automatic());
        assert!(!recipe(Language::Java).is_automatic());
        assert_eq!(
            recipe(Language::JavaScript).describe(),
            "npm install typescript@7"
        );
    }

    #[test]
    fn plans_use_the_ide_folder() {
        let dir = Path::new("/srv/ide");
        let found = |exe: &str| Some(PathBuf::from(format!("/usr/bin/{exe}")));
        let steps = plan(Language::Scss, dir, found).unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].program, Path::new("/usr/bin/npm"));
        assert!(steps[0].args.contains(&"/srv/ide/npm/css".to_owned()));
        assert!(
            steps[0]
                .args
                .contains(&"vscode-langservers-extracted".to_owned())
        );
        // No npm: bun does the same job.
        let only_bun = |exe: &str| (exe == "bun").then(|| PathBuf::from("/b/bun"));
        let steps = plan(Language::Html, dir, only_bun).unwrap();
        assert_eq!(steps[0].args[0], "add");
        // Python servers get a private venv first.
        let steps = plan(Language::Python, dir, found).unwrap();
        assert_eq!(steps.len(), 2);
        assert_eq!(steps[0].args[..2], ["-m".to_owned(), "venv".to_owned()]);
        assert!(steps[1].program.starts_with("/srv/ide/python"));
        // Nothing to run with: a clear error.
        let none = |_: &str| None;
        let e = plan(Language::Html, dir, none).unwrap_err();
        assert!(e.contains("Node.js"), "{e}");
        assert!(plan(Language::Java, dir, found).is_err());
        // Each language installs into its own npm folder.
        assert_ne!(
            npm_folder(dir, Language::Vue),
            npm_folder(dir, Language::JavaScript)
        );
        assert_eq!(npm_folder(dir, Language::Less), dir.join("npm/css"));
    }

    #[test]
    fn failing_step_reports_its_output() {
        let sh = PathBuf::from("/bin/sh");
        if !sh.is_file() {
            return;
        }
        let ok = Step {
            program: sh.clone(),
            args: vec!["-c".into(), "true".into()],
            cwd: None,
        };
        assert!(run_steps(&[ok]).is_ok());
        let bad = Step {
            program: sh,
            args: vec!["-c".into(), "echo 'E404 not found' >&2; exit 1".into()],
            cwd: None,
        };
        let e = run_steps(&[bad]).unwrap_err();
        assert!(e.contains("E404"), "{e}");
    }
}

#[cfg(test)]
mod install_tests {
    use super::*;

    /// Installs the web servers for real with npm into
    /// `$DAEDALUS_SERVERS_DIR` (network needed), then finds them.
    /// `DAEDALUS_SERVERS_DIR=/tmp/x cargo test -p daedalus-core -- --ignored real_install`
    #[test]
    #[ignore]
    fn real_install_of_web_servers() {
        let Some(dir) = std::env::var_os("DAEDALUS_SERVERS_DIR").map(PathBuf::from) else {
            eprintln!("set DAEDALUS_SERVERS_DIR; skipping");
            return;
        };
        for lang in [
            Language::Html,
            Language::TypeScript,
            Language::Vue,
            Language::Svelte,
        ] {
            let steps = plan(lang, &dir, crate::lsp::locate_exe).expect("plan");
            run_steps(&steps).expect("install");
            // Found: the one just installed, or one already on the machine.
            let spec = crate::lsp::find_server_in(lang, None).expect("installed server found");
            assert!(
                bin_dirs_in(&dir).iter().any(|d| d.is_dir()),
                "nothing installed"
            );
            eprintln!("{lang:?}: {} {:?}", spec.program.display(), spec.args);
        }
    }
}
