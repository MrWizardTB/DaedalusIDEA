//! External language servers, as data only.
//!
//! The IDE never downloads, installs or suggests servers: every language is
//! served by the bundled `daedalus-ls` (Daedalus LS 2.0). A server already
//! on `PATH` is used only behind Settings › Language Servers › Advanced
//! ("Use a server already on PATH", off by default). A [`Recipe`] is
//! reference data kept with each language; it is not shown.

use std::path::Path;

/// A server that can serve a language, tried in order.
#[derive(Clone, Copy, Debug)]
pub struct ServerCandidate {
    pub exe: &'static str,
    pub args: &'static [&'static str],
    /// Extra check on a found program (`tsc` serves LSP only from v7).
    pub accept: Option<fn(&Path) -> bool>,
}

/// How a person would install a language's server themselves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recipe {
    Npm(&'static [&'static str]),
    Pip(&'static [&'static str]),
    Rustup(&'static str),
    Go(&'static str),
    Cargo(&'static [&'static str]),
    Dotnet(&'static str),
    /// Free text ("Download marksman from its GitHub releases…").
    Manual(&'static str),
}

impl Recipe {
    /// The command, as a person would type it.
    pub fn describe(self) -> String {
        match self {
            Self::Npm(p) => format!("npm install {}", p.join(" ")),
            Self::Pip(p) => format!("pip install {}", p.join(" ")),
            Self::Rustup(c) => format!("rustup component add {c}"),
            Self::Go(m) => format!("go install {m}@latest"),
            Self::Cargo(a) => format!("cargo install {}", a.join(" ")),
            Self::Dotnet(t) => format!("dotnet tool install --global {t}"),
            Self::Manual(t) => t.to_owned(),
        }
    }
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

#[cfg(test)]
mod tests {
    #[test]
    fn hints_are_commands_or_text_never_urls_to_fetch() {
        for l in crate::more_languages::EXTRA {
            let h = l.recipe.describe();
            assert!(
                !h.contains("curl") && !h.contains("wget"),
                "{}: {h}",
                l.name
            );
        }
    }
}
