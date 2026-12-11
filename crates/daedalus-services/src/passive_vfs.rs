//! Opening a project never runs project code.
//!
//! Everything the IDE does on its own when a folder is opened (detecting
//! languages and run configurations, reading the branch, bookmarks and
//! breakpoints, indexing, the Git snapshot) only *reads* files. This module
//! is the read-only file API for that: it has no way to write, create,
//! execute or spawn anything, and it refuses paths that leave the project
//! (`..`, absolute paths). Build scripts (`build.rs`), package hooks
//! (`postinstall`), `setup.py`, `gradlew`, Makefiles, `.envrc` and editor
//! task files are plain text to it.
//!
//! Running anything from the project needs an explicit user action (Run,
//! Debug, Build, a terminal). Language servers started on open come from
//! PATH, the toolchain vault or the bundled `daedalus-ls`, never from the
//! project (`lsp::tests::never_runs_servers_from_the_project`). The
//! end-to-end check is `daedalus-core/tests/passive_open.rs`.
//!
//! Scope: language detection and the branch read go through here. The
//! tree scan and the index live in `daedalus-lang` (below this crate) and
//! only read too; run-configuration detection, bookmarks and breakpoints
//! still use `std::fs` reads directly. STUB(v6): route them through
//! [`PassiveVfs`]. Gap: a started language server may itself run project
//! code (rust-analyzer build scripts / proc macros); see the test.

use std::io;
use std::path::{Component, Path, PathBuf};

/// One directory entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
}

/// Read-only view of one project folder.
#[derive(Clone, Debug)]
pub struct PassiveVfs {
    root: PathBuf,
}

/// Files larger than this are not read by the passive layer (a planted
/// multi-gigabyte file must not stall opening a project).
pub const MAX_READ: u64 = 16 * 1024 * 1024;

impl PassiveVfs {
    pub fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// `rel` inside the root; refuses absolute paths and `..`.
    pub fn resolve(&self, rel: impl AsRef<Path>) -> io::Result<PathBuf> {
        let rel = rel.as_ref();
        if rel
            .components()
            .any(|c| !matches!(c, Component::Normal(_) | Component::CurDir))
        {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("{} is outside the project", rel.display()),
            ));
        }
        Ok(self.root.join(rel))
    }

    pub fn exists(&self, rel: impl AsRef<Path>) -> bool {
        self.resolve(rel).is_ok_and(|p| p.exists())
    }

    pub fn is_file(&self, rel: impl AsRef<Path>) -> bool {
        self.resolve(rel).is_ok_and(|p| p.is_file())
    }

    pub fn is_dir(&self, rel: impl AsRef<Path>) -> bool {
        self.resolve(rel).is_ok_and(|p| p.is_dir())
    }

    /// The file's bytes (at most [`MAX_READ`]).
    pub fn read(&self, rel: impl AsRef<Path>) -> io::Result<Vec<u8>> {
        let path = self.resolve(rel)?;
        let len = std::fs::metadata(&path)?.len();
        if len > MAX_READ {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("{} is too large to read on open", path.display()),
            ));
        }
        std::fs::read(path)
    }

    pub fn read_to_string(&self, rel: impl AsRef<Path>) -> io::Result<String> {
        String::from_utf8(self.read(rel)?)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// Entries of a folder, sorted by name.
    pub fn read_dir(&self, rel: impl AsRef<Path>) -> io::Result<Vec<Entry>> {
        let mut out: Vec<Entry> = std::fs::read_dir(self.resolve(rel)?)?
            .flatten()
            .map(|e| Entry {
                name: e.file_name().to_string_lossy().into_owned(),
                is_dir: e.file_type().is_ok_and(|t| t.is_dir()),
            })
            .collect();
        out.sort_by(|a, b| a.name.cmp(&b.name));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_inside_and_refuses_outside() {
        let dir = std::env::temp_dir().join(format!("daedalus-pvfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/main.rs"), "fn main() {}\n").unwrap();
        let v = PassiveVfs::new(&dir);
        assert!(v.exists("src/main.rs") && v.is_file("src/main.rs") && v.is_dir("src"));
        assert_eq!(v.read_to_string("./src/main.rs").unwrap(), "fn main() {}\n");
        assert_eq!(
            v.read_dir("").unwrap(),
            [Entry {
                name: "src".into(),
                is_dir: true
            }]
        );
        assert!(!v.exists("../etc/passwd"));
        assert_eq!(
            v.read("/etc/hostname").unwrap_err().kind(),
            io::ErrorKind::PermissionDenied
        );
        assert!(v.read("src/../../x").is_err());
        let _ = std::fs::remove_dir_all(dir);
    }
}
