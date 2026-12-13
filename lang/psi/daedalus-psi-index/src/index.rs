//! [`StubIndex`]: path → stubs for a whole project, queried by name.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use daedalus_lang::Language;
use daedalus_psi_core::PsiKind;

use crate::fuzzy;
use crate::stub::{FileStamp, FileStubs, Stub, stubs_of};

/// Only files up to this size are parsed for stubs.
pub const MAX_FILE_BYTES: u64 = 512 * 1024;
/// At most this many files are parsed per [`StubIndex::refresh`].
pub const MAX_PARSED_FILES: usize = 5_000;

/// The stubs of every indexed file, keyed by path (relative to the project
/// root when built by [`StubIndex::refresh`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StubIndex {
    files: BTreeMap<PathBuf, FileStubs>,
}

/// One query result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StubHit {
    pub path: PathBuf,
    pub stub: Stub,
    /// Higher is better (see [`crate::fuzzy::score`]).
    pub score: i32,
}

/// What a [`StubIndex::refresh`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RefreshStats {
    /// Files read and parsed.
    pub parsed: usize,
    /// Files whose stubs were kept (same metadata or same content).
    pub reused: usize,
    /// Files dropped (gone, too large, no longer source).
    pub removed: usize,
    /// Stopped early (cancelled or the parse limit).
    pub truncated: bool,
}

/// Whether `lang` is worth indexing (code, not data or prose).
pub fn indexable(lang: Language) -> bool {
    !matches!(
        lang,
        Language::PlainText
            | Language::Toml
            | Language::Json
            | Language::Markdown
            | Language::Shell
            | Language::Css
            | Language::Scss
            | Language::Less
            | Language::Html
    )
}

fn mtime_ns(meta: &std::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX))
}

impl StubIndex {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn file_count(&self) -> usize {
        self.files.len()
    }

    pub fn stub_count(&self) -> usize {
        self.files.values().map(|f| f.stubs.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn get(&self, path: &Path) -> Option<&FileStubs> {
        self.files.get(path)
    }

    /// Every file with its stubs, by path.
    pub fn files(&self) -> impl Iterator<Item = (&Path, &FileStubs)> {
        self.files.iter().map(|(p, f)| (p.as_path(), f))
    }

    /// Whether `path` is indexed with this stamp (same metadata or hash).
    pub fn is_fresh(&self, path: &Path, stamp: &FileStamp) -> bool {
        self.files
            .get(path)
            .is_some_and(|f| f.stamp.same_metadata(stamp) || f.stamp.hash == stamp.hash)
    }

    /// Set the stubs of one file (incremental update).
    pub fn set_file(&mut self, path: impl Into<PathBuf>, stubs: FileStubs) {
        self.files.insert(path.into(), stubs);
    }

    pub fn remove_file(&mut self, path: &Path) -> Option<FileStubs> {
        self.files.remove(path)
    }

    /// Parse `text` and set the stubs of `path` (re-index after a save or
    /// an edit).
    pub fn index_text(
        &mut self,
        path: impl Into<PathBuf>,
        language: Language,
        text: &str,
        mtime_ns: i64,
    ) {
        let psi = daedalus_psi_parser::parse(language, text);
        self.set_file(
            path,
            FileStubs {
                language: language.display_name().to_owned(),
                stamp: FileStamp::of_text(text, mtime_ns),
                stubs: stubs_of(&psi),
            },
        );
    }

    /// Re-index one file from disk (`root.join(rel)`); returns whether it
    /// was parsed (false: unchanged, removed or not indexable).
    pub fn update_file(&mut self, root: &Path, rel: &Path) -> bool {
        let lang = Language::from_path(rel);
        let path = root.join(rel);
        let meta = match std::fs::metadata(&path) {
            Ok(m) if m.is_file() && m.len() <= MAX_FILE_BYTES && indexable(lang) => m,
            _ => {
                self.files.remove(rel);
                return false;
            }
        };
        let mtime = mtime_ns(&meta);
        if let Some(f) = self.files.get(rel)
            && f.stamp.mtime_ns == mtime
            && f.stamp.len == meta.len()
        {
            return false;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            self.files.remove(rel);
            return false;
        };
        let stamp = FileStamp::of_text(&text, mtime);
        if let Some(f) = self.files.get_mut(rel)
            && f.stamp.hash == stamp.hash
        {
            f.stamp = stamp;
            return false;
        }
        self.index_text(rel, lang, &text, mtime);
        true
    }

    /// Bring the index in line with `files` (paths relative to `root`):
    /// unchanged files keep their stubs, changed ones are parsed again,
    /// files not listed are dropped. `cancel` stops early.
    pub fn refresh<'a>(
        &mut self,
        root: &Path,
        files: impl IntoIterator<Item = &'a Path>,
        cancel: &AtomicBool,
    ) -> RefreshStats {
        let mut stats = RefreshStats::default();
        let mut keep: BTreeMap<PathBuf, FileStubs> = BTreeMap::new();
        for rel in files {
            if cancel.load(Ordering::Relaxed) || stats.parsed >= MAX_PARSED_FILES {
                stats.truncated = true;
                break;
            }
            if !indexable(Language::from_path(rel)) {
                continue;
            }
            // Move the old entry over, then update it in place.
            let had = self.files.remove(rel);
            let mut one = StubIndex::default();
            if let Some(old) = had {
                one.files.insert(rel.to_path_buf(), old);
            }
            if one.update_file(root, rel) {
                stats.parsed += 1;
            } else if one.files.contains_key(rel) {
                stats.reused += 1;
            }
            if let Some(f) = one.files.remove(rel) {
                keep.insert(rel.to_path_buf(), f);
            }
        }
        if stats.truncated {
            // Keep what was not visited rather than dropping it.
            keep.extend(std::mem::take(&mut self.files));
        } else {
            stats.removed = self.files.len();
        }
        self.files = keep;
        stats
    }

    /// Stubs whose name matches `query` (fuzzy), best first, at most
    /// `limit`. Ties: shorter names, then path order.
    pub fn query(&self, query: &str, limit: usize) -> Vec<StubHit> {
        self.query_where(query, limit, |_| true)
    }

    /// [`Self::query`] restricted to stubs whose kind passes `keep`.
    pub fn query_where(
        &self,
        query: &str,
        limit: usize,
        keep: impl Fn(PsiKind) -> bool,
    ) -> Vec<StubHit> {
        let mut hits: Vec<StubHit> = Vec::new();
        for (path, f) in &self.files {
            for stub in &f.stubs {
                if !keep(stub.kind) {
                    continue;
                }
                if let Some(score) = fuzzy::score(query, &stub.name) {
                    hits.push(StubHit {
                        path: path.clone(),
                        stub: stub.clone(),
                        score,
                    });
                }
            }
        }
        hits.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then(a.stub.name.len().cmp(&b.stub.name.len()))
                .then(a.path.cmp(&b.path))
                .then(a.stub.range.start.cmp(&b.stub.range.start))
        });
        hits.truncate(limit);
        hits
    }

    /// Every stub named exactly `name` (optionally of one kind).
    pub fn find(&self, name: &str, kind: Option<PsiKind>) -> Vec<(&Path, &Stub)> {
        self.files
            .iter()
            .flat_map(|(p, f)| f.stubs.iter().map(move |s| (p.as_path(), s)))
            .filter(|(_, s)| s.name == name && kind.is_none_or(|k| s.kind == k))
            .collect()
    }
}
