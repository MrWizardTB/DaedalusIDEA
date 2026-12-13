//! Search Everywhere symbols from the PSI stub index
//! (`daedalus-psi-index`) when it has been built for the open project; the
//! tree-sitter outline index (`index::ProjectIndex`) stays the fallback
//! until then. The stub index is persisted per project in the edition's
//! cache folder, so reopening a project only parses changed files.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use daedalus_psi_core::PsiKind;
use daedalus_psi_index::{StubIndex, content_hash};

use crate::search::{Candidate, Category, Target};
use crate::state::AppState;

/// The stub index of one project root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsiIndexState {
    pub root: PathBuf,
    pub index: Arc<StubIndex>,
}

/// Where the stub index of `root` is stored: `<cache>/psi/<hash>.db`.
pub fn store_path(cache: &Path, root: &Path) -> PathBuf {
    let key = content_hash(root.to_string_lossy().as_bytes());
    cache.join("psi").join(format!("{key:016x}.db"))
}

/// Load the stored stub index of `root` (if any), bring it up to date with
/// `files` (relative paths, as `index::build` lists them) and store it
/// again. Runs on the indexing thread; errors only cost the cache.
pub fn build_stub_index(root: &Path, files: &[PathBuf], cancel: &AtomicBool) -> StubIndex {
    let db = crate::edition::Dirs::current().map(|d| store_path(&d.cache, root));
    let mut index = db
        .as_deref()
        .and_then(|p| StubIndex::load(p).ok())
        .unwrap_or_default();
    let stats = index.refresh(root, files.iter().map(PathBuf::as_path), cancel);
    // A partial index is saved too (each file has its own stamp), so a
    // huge project continues where it stopped; an unchanged one is not
    // rewritten.
    let cancelled = cancel.load(std::sync::atomic::Ordering::Relaxed);
    if !cancelled
        && (stats.parsed > 0 || stats.removed > 0)
        && let Some(p) = db
    {
        let _ = index.save(&p);
    }
    index
}

/// Badge and category of a stub in Search Everywhere; `None` for kinds
/// not listed there (fields, variables: too many).
fn shown(kind: PsiKind) -> Option<(Category, char)> {
    if kind.is_type() {
        Some((Category::Classes, 'C'))
    } else if kind.is_callable() {
        Some((Category::Symbols, 'f'))
    } else {
        None
    }
}

impl AppState {
    /// Symbol candidates from the stub index, or `None` when it is not
    /// built for the open project (then the outline index is used).
    pub(crate) fn psi_symbol_candidates(&self) -> Option<Vec<Candidate>> {
        let psi = self.psi_index.as_ref()?;
        if self.project.root.as_ref() != Some(&psi.root) {
            return None;
        }
        let mut out = Vec::new();
        for (path, file) in psi.index.files() {
            let shown_path = path.display().to_string();
            for stub in &file.stubs {
                let Some((category, badge)) = shown(stub.kind) else {
                    continue;
                };
                let kind = stub.kind.label();
                let line = stub.line as usize;
                let detail = match &stub.container {
                    Some(c) => format!("{kind} · {c} · {shown_path}:{}", line + 1),
                    None => format!("{kind} · {shown_path}:{}", line + 1),
                };
                out.push(Candidate {
                    category,
                    badge,
                    label: stub.name.clone(),
                    detail,
                    target: Target::Location {
                        path: psi.root.join(path),
                        line,
                    },
                });
            }
        }
        Some(out)
    }

    /// Changes when the stub index does (Search Everywhere's cache key).
    pub fn psi_index_generation(&self) -> usize {
        self.psi_index
            .as_ref()
            .map_or(0, |p| p.index.file_count() * 13 + p.index.stub_count())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_become_candidates_for_the_open_project_only() {
        let mut state = AppState::default();
        let root = PathBuf::from("/p");
        state.project.root = Some(root.clone());
        assert!(state.psi_symbol_candidates().is_none());
        // Stubs as the parser makes them (no grammar needed here).
        let stub = |name: &str, kind, line, container: Option<&str>| daedalus_psi_index::Stub {
            name: name.into(),
            kind,
            range: Default::default(),
            name_range: Default::default(),
            line,
            container: container.map(Into::into),
        };
        let mut index = StubIndex::new();
        index.set_file(
            "src/m.rs",
            daedalus_psi_index::FileStubs {
                language: "Rust".into(),
                stamp: Default::default(),
                stubs: vec![
                    stub("Maze", PsiKind::Struct, 0, None),
                    stub("w", PsiKind::Field, 0, Some("Maze")),
                    stub("solve", PsiKind::Method, 1, Some("Maze")),
                ],
            },
        );
        state.psi_index = Some(PsiIndexState {
            root: root.clone(),
            index: Arc::new(index),
        });
        let c = state.psi_symbol_candidates().unwrap();
        let labels: Vec<(&str, char, &str)> = c
            .iter()
            .map(|c| (c.label.as_str(), c.badge, c.detail.as_str()))
            .collect();
        assert_eq!(
            labels,
            [
                ("Maze", 'C', "Struct · src/m.rs:1"),
                ("solve", 'f', "Method · Maze · src/m.rs:2"),
            ]
        );
        assert_eq!(
            c[1].target,
            Target::Location {
                path: root.join("src/m.rs"),
                line: 1
            }
        );
        // Search Everywhere uses them instead of the outline index.
        let all = state.search_candidates();
        assert!(all.iter().any(|c| c.detail.starts_with("Method · Maze")));
        state.project.root = Some(PathBuf::from("/other"));
        assert!(state.psi_symbol_candidates().is_none());
        assert_ne!(state.psi_index_generation(), 0);
    }

    #[test]
    fn store_paths_differ_per_project() {
        let c = Path::new("/cache");
        assert_ne!(
            store_path(c, Path::new("/a")),
            store_path(c, Path::new("/b"))
        );
        assert!(store_path(c, Path::new("/a")).starts_with("/cache/psi"));
    }
}
