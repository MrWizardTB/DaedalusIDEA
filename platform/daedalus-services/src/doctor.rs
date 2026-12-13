//! Toolchain doctor: which tools an edition needs, whether this machine has
//! them (path and `--version`), and how to get the missing ones.
//!
//! Probing runs each tool found on the IDE's tool PATH (see
//! [`crate::lsp::tool_command`]) with its version flag, all in parallel,
//! each with a short time limit; call it off the UI thread. Nothing is
//! downloaded or installed here. Exposed as [`crate::toolchains::probe`].

use std::io::Read;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::{Duration, Instant};

/// Time limit for one `<tool> --version` (a cold JVM is the slowest).
pub const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// One tool an edition uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Need {
    /// What the user sees ("Rust compiler").
    pub label: &'static str,
    /// Executable names to look for, first found wins.
    pub exes: &'static [&'static str],
    pub flag: &'static str,
    /// Missing it blocks running code (status-bar hint); otherwise optional.
    pub required: bool,
    /// Package names: (apt, dnf, pacman, brew, winget). Empty: no package.
    pub packages: [&'static str; 5],
    /// Install command when no package manager has it (or it is better).
    pub custom: Option<&'static str>,
}

/// What the probe found for one tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolStatus {
    pub tool: &'static str,
    /// Executable that was looked for / found.
    pub exe: &'static str,
    pub found: bool,
    /// First line of `--version` ("" when not found, "did not answer" on a timeout).
    pub version: String,
    pub path: Option<PathBuf>,
    /// Command (or instruction) that installs it on this OS; "" when found.
    pub fix_hint: String,
    pub required: bool,
}

const fn need(
    label: &'static str,
    exes: &'static [&'static str],
    flag: &'static str,
    required: bool,
    packages: [&'static str; 5],
) -> Need {
    Need {
        label,
        exes,
        flag,
        required,
        packages,
        custom: None,
    }
}

const RUSTUP: &str = "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh";

const RUSTC: Need = Need {
    custom: Some(RUSTUP),
    ..need(
        "Rust compiler",
        &["rustc"],
        "--version",
        true,
        ["", "", "", "", "Rustlang.Rustup"],
    )
};
const CARGO: Need = Need {
    custom: Some(RUSTUP),
    ..need(
        "Cargo",
        &["cargo"],
        "--version",
        true,
        ["", "", "", "", "Rustlang.Rustup"],
    )
};
const PYTHON: Need = need(
    "Python",
    &["python3", "python"],
    "--version",
    true,
    [
        "python3",
        "python3",
        "python",
        "python",
        "Python.Python.3.13",
    ],
);
const RUFF: Need = Need {
    custom: Some("uv tool install ruff"),
    ..need(
        "Ruff",
        &["ruff"],
        "--version",
        false,
        ["", "ruff", "ruff", "ruff", ""],
    )
};
const UV: Need = Need {
    custom: Some("curl -LsSf https://astral.sh/uv/install.sh | sh"),
    ..need(
        "uv",
        &["uv"],
        "--version",
        false,
        ["", "uv", "uv", "uv", "astral-sh.uv"],
    )
};
const NODE: Need = need(
    "Node.js",
    &["node"],
    "--version",
    true,
    ["nodejs", "nodejs", "nodejs", "node", "OpenJS.NodeJS.LTS"],
);
const NPM: Need = need(
    "npm",
    &["npm"],
    "--version",
    true,
    ["npm", "npm", "npm", "node", "OpenJS.NodeJS.LTS"],
);
const GO: Need = need(
    "Go",
    &["go"],
    "version",
    true,
    ["golang-go", "golang", "go", "go", "GoLang.Go"],
);
const JAVA: Need = need(
    "Java runtime",
    &["java"],
    "-version",
    true,
    [
        "openjdk-21-jdk",
        "java-21-openjdk-devel",
        "jdk21-openjdk",
        "openjdk@21",
        "EclipseAdoptium.Temurin.21.JDK",
    ],
);
const JAVAC: Need = need(
    "Java compiler",
    &["javac"],
    "-version",
    true,
    [
        "openjdk-21-jdk",
        "java-21-openjdk-devel",
        "jdk21-openjdk",
        "openjdk@21",
        "EclipseAdoptium.Temurin.21.JDK",
    ],
);
const GRADLE: Need = need(
    "Gradle",
    &["gradle"],
    "--version",
    false,
    ["gradle", "gradle", "gradle", "gradle", "Gradle.Gradle"],
);
const MAVEN: Need = need(
    "Maven",
    &["mvn"],
    "--version",
    false,
    ["maven", "maven", "maven", "maven", "Apache.Maven"],
);
const DOTNET: Need = need(
    ".NET SDK",
    &["dotnet"],
    "--version",
    true,
    [
        "dotnet-sdk-8.0",
        "dotnet-sdk-8.0",
        "dotnet-sdk",
        "dotnet-sdk",
        "Microsoft.DotNet.SDK.8",
    ],
);
const CC: Need = Need {
    custom: if cfg!(target_os = "macos") {
        Some("xcode-select --install")
    } else {
        None
    },
    ..need(
        "C compiler",
        &["cc", "gcc", "clang"],
        "--version",
        true,
        ["build-essential", "gcc", "base-devel", "", "LLVM.LLVM"],
    )
};
const CMAKE: Need = need(
    "CMake",
    &["cmake"],
    "--version",
    false,
    ["cmake", "cmake", "cmake", "cmake", "Kitware.CMake"],
);
const PHP: Need = need(
    "PHP",
    &["php"],
    "--version",
    true,
    ["php-cli", "php-cli", "php", "php", "PHP.PHP"],
);
const RUBY: Need = need(
    "Ruby",
    &["ruby"],
    "--version",
    true,
    ["ruby", "ruby", "ruby", "ruby", "RubyInstallerTeam.Ruby.3.3"],
);
const LUA: Need = need(
    "Lua",
    &["lua", "lua5.4", "luajit"],
    "-v",
    false,
    ["lua5.4", "lua", "lua", "lua", "DEVCOM.Lua"],
);
const ZIG: Need = need(
    "Zig",
    &["zig"],
    "version",
    true,
    ["zig", "zig", "zig", "zig", "zig.zig"],
);
const GHC: Need = need(
    "GHC (Haskell)",
    &["ghc", "stack", "cabal"],
    "--version",
    false,
    ["ghc", "ghc", "ghc", "ghc", "Haskell.GHCup"],
);
const ELIXIR: Need = need(
    "Elixir",
    &["elixir"],
    "--version",
    false,
    ["elixir", "elixir", "elixir", "elixir", "ElixirLang.Elixir"],
);
const OCAML: Need = need(
    "OCaml",
    &["ocaml", "opam"],
    "-version",
    false,
    ["ocaml", "ocaml", "ocaml", "ocaml", ""],
);
const CLOJURE: Need = need(
    "Clojure CLI",
    &["clojure", "clj"],
    "--version",
    false,
    ["clojure", "clojure", "clojure", "clojure", ""],
);
const DOCKER: Need = need(
    "Docker",
    &["docker"],
    "--version",
    false,
    [
        "docker.io",
        "moby-engine",
        "docker",
        "docker",
        "Docker.DockerDesktop",
    ],
);
const TERRAFORM: Need = Need {
    custom: Some("https://developer.hashicorp.com/terraform/install"),
    ..need(
        "Terraform",
        &["terraform"],
        "--version",
        false,
        [
            "",
            "",
            "terraform",
            "hashicorp/tap/terraform",
            "Hashicorp.Terraform",
        ],
    )
};
const SQLITE: Need = need(
    "SQLite",
    &["sqlite3"],
    "--version",
    false,
    ["sqlite3", "sqlite", "sqlite", "sqlite", "SQLite.SQLite"],
);
const MYSQL: Need = need(
    "MySQL client",
    &["mysql", "mariadb"],
    "--version",
    false,
    [
        "default-mysql-client",
        "mariadb",
        "mariadb-clients",
        "mysql-client",
        "Oracle.MySQL",
    ],
);
const GIT: Need = need(
    "Git",
    &["git"],
    "--version",
    true,
    ["git", "git", "git", "git", "Git.Git"],
);

/// Tools edition `slug` uses (`None`: the all-languages build: all of them).
pub fn needs(slug: Option<&str>) -> Vec<Need> {
    let list: &[Need] = match slug {
        Some("rust") => &[RUSTC, CARGO, GIT],
        Some("python") => &[PYTHON, RUFF, UV, GIT],
        Some("web") => &[NODE, NPM, GIT],
        Some("go") => &[GO, GIT],
        Some("java") => &[JAVA, JAVAC, GRADLE, MAVEN, GIT],
        Some("cs") => &[DOTNET, GIT],
        Some("cpp") => &[CC, CMAKE, GIT],
        Some("php") => &[PHP, SQLITE, MYSQL, NODE, GIT],
        Some("scripting") => &[RUBY, PYTHON, GIT],
        Some("zig") => &[ZIG, GIT],
        Some("lua") => &[LUA, GIT],
        Some("functional") => &[GHC, ELIXIR, OCAML, CLOJURE, GIT],
        Some("mobile") => &[JAVA, GRADLE, NODE, NPM, GIT],
        Some("devops") => &[DOCKER, TERRAFORM, SQLITE, PYTHON, GIT],
        Some("data") => &[SQLITE, MYSQL, PYTHON, GIT],
        Some("lite") => &[GIT],
        // Academy runs the tutorials' examples: Python, Rust and JavaScript.
        // No Git: the education edition has no version control.
        Some("academy") => &[PYTHON, RUSTC, CARGO, NODE],
        Some(_) => &[GIT],
        None => &[
            RUSTC, CARGO, PYTHON, RUFF, UV, NODE, NPM, GO, JAVA, JAVAC, GRADLE, MAVEN, DOTNET, CC,
            CMAKE, PHP, RUBY, LUA, ZIG, GHC, ELIXIR, OCAML, CLOJURE, DOCKER, TERRAFORM, SQLITE,
            MYSQL, GIT,
        ],
    };
    let mut list = list.to_vec();
    if slug.is_none() {
        // The all-languages build needs no one toolchain: only Git is
        // required (no permanent "missing" hint for every other language).
        for n in &mut list {
            n.required = n.label == "Git";
        }
    }
    list
}

/// Which package manager this machine uses: index into `Need::packages`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackageManager {
    Apt,
    Dnf,
    Pacman,
    Brew,
    Winget,
}

impl PackageManager {
    pub fn detect() -> Self {
        if cfg!(windows) {
            return Self::Winget;
        }
        if cfg!(target_os = "macos") {
            return Self::Brew;
        }
        let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        Self::from_os_release(&release)
    }

    /// From `/etc/os-release` (`ID=` and `ID_LIKE=`).
    pub fn from_os_release(text: &str) -> Self {
        let ids: Vec<&str> = text
            .lines()
            .filter_map(|l| l.strip_prefix("ID=").or_else(|| l.strip_prefix("ID_LIKE=")))
            .flat_map(|v| v.trim_matches('"').split_whitespace())
            .collect();
        let has = |names: &[&str]| ids.iter().any(|i| names.contains(i));
        if has(&["fedora", "rhel", "centos", "rocky", "almalinux"]) {
            Self::Dnf
        } else if has(&["arch", "manjaro", "endeavouros"]) {
            Self::Pacman
        } else {
            Self::Apt
        }
    }

    fn index(self) -> usize {
        self as usize
    }

    fn install(self, pkg: &str) -> String {
        match self {
            Self::Apt => format!("sudo apt install {pkg}"),
            Self::Dnf => format!("sudo dnf install {pkg}"),
            Self::Pacman => format!("sudo pacman -S {pkg}"),
            Self::Brew => format!("brew install {pkg}"),
            Self::Winget => format!("winget install {pkg}"),
        }
    }
}

/// The command that installs `n` with `pm` (a custom installer such as
/// rustup wins where it is the recommended way).
pub fn fix_hint(n: &Need, pm: PackageManager) -> String {
    let pkg = n.packages[pm.index()];
    match (n.custom, pkg.is_empty()) {
        // rustup and uv install per user, without root: preferred on Unix.
        (Some(c), _) if pm != PackageManager::Winget => c.to_owned(),
        (_, false) => pm.install(pkg),
        (Some(c), true) => c.to_owned(),
        (None, true) => format!("Install {} and put it on PATH", n.label),
    }
}

/// First line of `path flag` (stdout, else stderr: `java -version`), or
/// "did not answer" after [`PROBE_TIMEOUT`].
fn version_of(path: &std::path::Path, flag: &str) -> String {
    let mut cmd = crate::lsp::tool_command(path);
    cmd.arg(flag)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let Ok(mut child) = crate::supervisor::TreeChild::spawn(&mut cmd) else {
        return String::new();
    };
    let c = child.child_mut();
    let (mut out, mut err) = (c.stdout.take(), c.stderr.take());
    // Read on threads: a chatty tool must not block on a full pipe, and a
    // daemon it leaves behind holding the pipes must not block the probe.
    let read = |pipe: Option<Box<dyn Read + Send>>| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(mut p) = pipe {
                let _ = p.read_to_string(&mut s);
            }
            let _ = tx.send(s);
        });
        rx
    };
    let o = read(out.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let e = read(err.take().map(|p| Box::new(p) as Box<dyn Read + Send>));
    let deadline = Instant::now() + PROBE_TIMEOUT;
    while !child.exited() {
        if Instant::now() >= deadline {
            child.kill();
            return "did not answer".into();
        }
        std::thread::sleep(Duration::from_millis(15));
    }
    // Anything the tool left in its group goes too (the leader is reaped).
    child.kill();
    let wait = Duration::from_secs(1);
    let out = o.recv_timeout(wait).unwrap_or_default();
    let text = if out.trim().is_empty() {
        e.recv_timeout(wait).unwrap_or_default()
    } else {
        out
    };
    crate::structure::version_line(&text)
}

fn probe_need(n: Need, pm: PackageManager) -> ToolStatus {
    let found = n
        .exes
        .iter()
        .find_map(|e| crate::lsp::locate_exe(e).map(|p| (*e, p)));
    match found {
        Some((exe, path)) => ToolStatus {
            tool: n.label,
            exe,
            found: true,
            version: version_of(&path, n.flag),
            path: Some(path),
            fix_hint: String::new(),
            required: n.required,
        },
        None => ToolStatus {
            tool: n.label,
            exe: n.exes[0],
            found: false,
            version: String::new(),
            path: None,
            fix_hint: fix_hint(&n, pm),
            required: n.required,
        },
    }
}

/// Probe every tool edition `slug` uses, in parallel (blocking: run it off
/// the UI thread). Same order as [`needs`].
pub fn probe(slug: Option<&str>) -> Vec<ToolStatus> {
    let pm = PackageManager::detect();
    let mut out = Vec::new();
    // A few at a time: the all-languages list starts several JVMs.
    for batch in needs(slug).chunks(6) {
        let handles: Vec<_> = batch
            .iter()
            .map(|&n| (n, std::thread::spawn(move || probe_need(n, pm))))
            .collect();
        out.extend(
            handles
                .into_iter()
                .map(|(n, h)| h.join().unwrap_or_else(|_| probe_failed(n, pm))),
        );
    }
    out
}

fn probe_failed(n: Need, pm: PackageManager) -> ToolStatus {
    ToolStatus {
        tool: n.label,
        exe: n.exes[0],
        found: false,
        version: String::new(),
        path: None,
        fix_hint: fix_hint(&n, pm),
        required: n.required,
    }
}

/// Probe for this build's edition.
pub fn probe_current() -> Vec<ToolStatus> {
    probe(crate::edition::current().map(|e| e.slug))
}

/// Required tools that are missing (the status-bar hint).
pub fn missing_required(tools: &[ToolStatus]) -> Vec<&ToolStatus> {
    tools.iter().filter(|t| t.required && !t.found).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edition_has_needs_and_hints() {
        for e in crate::edition::EDITIONS {
            let n = needs(Some(e.slug));
            assert!(!n.is_empty(), "{}", e.slug);
            for pm in [
                PackageManager::Apt,
                PackageManager::Dnf,
                PackageManager::Pacman,
                PackageManager::Brew,
                PackageManager::Winget,
            ] {
                for need in &n {
                    assert!(!fix_hint(need, pm).is_empty());
                }
            }
        }
        assert!(!needs(Some("academy")).iter().any(|n| n.label == "Git"));
        assert!(needs(None).len() > 20);
        let required: Vec<_> = needs(None)
            .into_iter()
            .filter(|n| n.required)
            .map(|n| n.label)
            .collect();
        assert_eq!(required, ["Git"]);
        assert!(needs(Some("rust")).iter().all(|n| n.required));
    }

    #[test]
    fn hints_follow_the_package_manager() {
        assert_eq!(
            PackageManager::from_os_release("ID=fedora\nVERSION_ID=41\n"),
            PackageManager::Dnf
        );
        assert_eq!(
            PackageManager::from_os_release("ID=pop\nID_LIKE=\"ubuntu debian\"\n"),
            PackageManager::Apt
        );
        assert_eq!(
            PackageManager::from_os_release("ID=endeavouros\nID_LIKE=arch\n"),
            PackageManager::Pacman
        );
        assert_eq!(
            fix_hint(&GO, PackageManager::Dnf),
            "sudo dnf install golang"
        );
        assert_eq!(fix_hint(&RUSTC, PackageManager::Apt), RUSTUP);
        assert_eq!(
            fix_hint(&RUSTC, PackageManager::Winget),
            "winget install Rustlang.Rustup"
        );
        assert_eq!(
            fix_hint(&TERRAFORM, PackageManager::Apt),
            "https://developer.hashicorp.com/terraform/install"
        );
    }

    #[cfg(unix)]
    #[test]
    fn probe_finds_present_tools_and_reports_missing_ones() {
        let _langs = crate::edition::all_languages();
        let sh = probe_need(
            need("Shell", &["sh"], "-c", true, ["", "", "", "", ""]),
            PackageManager::Apt,
        );
        assert!(sh.found && sh.path.is_some(), "{sh:?}");
        let none = probe_need(
            need(
                "Nothing",
                &["daedalus-no-such-tool"],
                "--version",
                true,
                ["x", "", "", "", ""],
            ),
            PackageManager::Apt,
        );
        assert!(!none.found);
        assert_eq!(none.fix_hint, "sudo apt install x");
        assert_eq!(missing_required(&[sh, none]).len(), 1);
        // The real list runs within the time limit (all in parallel).
        let t = Instant::now();
        let all = probe(Some("lite"));
        assert_eq!(all.len(), 1);
        assert!(t.elapsed() < PROBE_TIMEOUT + Duration::from_secs(3));
    }
}
