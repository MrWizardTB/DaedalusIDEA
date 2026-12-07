//! Local History: earlier versions of files, kept by the IDE itself (no VCS
//! needed). A snapshot is taken when a file is saved and before a refactoring
//! rewrites it; each can be compared with the current text and restored.
//!
//! Storage, under one folder:
//! - `objects.git/`: a private bare git repository holding each version as a
//!   blob (zlib-compressed, stored once per distinct content);
//! - `index.db`: SQLite, one row per snapshot (file, blob id, time, cause).
//!
//! Nothing is opened until the first snapshot or query, so an IDE that never
//! saves pays nothing at start-up.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use git2::{ObjectType, Oid, Repository};
use rusqlite::{Connection, OptionalExtension, params};

/// Files larger than this are not kept.
pub const MAX_FILE_BYTES: usize = 2 * 1024 * 1024;
/// Snapshots older than this are dropped by [`History::prune`] by default.
pub const KEEP_DAYS: u32 = 30;

/// Why a snapshot was taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cause {
    /// The text written by a save.
    Save,
    /// What was on disk before a save, when history did not have it yet
    /// (the first save of a file, or a change made outside the IDE).
    BeforeSave,
    /// Before a refactoring rewrote the file (its label, e.g. `Rename a → b`).
    Refactor(String),
    /// The text replaced by restoring an older version.
    BeforeRestore,
}

impl Cause {
    fn encode(&self) -> String {
        match self {
            Self::Save => "save".into(),
            Self::BeforeSave => "before-save".into(),
            Self::Refactor(what) => format!("refactor:{what}"),
            Self::BeforeRestore => "before-restore".into(),
        }
    }

    fn decode(s: &str) -> Self {
        match s {
            "before-save" => Self::BeforeSave,
            "before-restore" => Self::BeforeRestore,
            _ => match s.strip_prefix("refactor:") {
                Some(what) => Self::Refactor(what.to_owned()),
                None => Self::Save,
            },
        }
    }

    /// How the History window names it.
    pub fn label(&self) -> String {
        match self {
            Self::Save => "Saved".into(),
            Self::BeforeSave => "Before save (on disk)".into(),
            Self::Refactor(what) => format!("Before {what}"),
            Self::BeforeRestore => "Before restore".into(),
        }
    }
}

/// One snapshot of a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Revision {
    pub id: i64,
    /// Milliseconds since the Unix epoch.
    pub at_ms: i64,
    pub cause: Cause,
    pub bytes: usize,
}

struct Open {
    repo: Repository,
    db: Connection,
}

/// The Local History store; cheap to create, opened on first use.
pub struct History {
    dir: PathBuf,
    open: Option<Open>,
}

impl std::fmt::Debug for History {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("History")
            .field("dir", &self.dir)
            .field("open", &self.open.is_some())
            .finish()
    }
}

fn err(e: impl std::fmt::Display) -> String {
    format!("Local History: {e}")
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

fn key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

impl History {
    /// A store in `dir`; nothing is touched yet.
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            open: None,
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Whether the store has been opened (for tests of laziness).
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    fn open(&mut self) -> Result<&mut Open, String> {
        if self.open.is_none() {
            std::fs::create_dir_all(&self.dir).map_err(err)?;
            let git = self.dir.join("objects.git");
            let repo = match Repository::open_bare(&git) {
                Ok(r) => r,
                Err(_) => Repository::init_bare(&git).map_err(err)?,
            };
            let db = Connection::open(self.dir.join("index.db")).map_err(err)?;
            db.busy_timeout(std::time::Duration::from_secs(5))
                .map_err(err)?;
            db.execute_batch(
                "PRAGMA journal_mode = WAL;
                 CREATE TABLE IF NOT EXISTS revisions (
                     id INTEGER PRIMARY KEY,
                     path TEXT NOT NULL,
                     oid TEXT NOT NULL,
                     at INTEGER NOT NULL,
                     cause TEXT NOT NULL,
                     bytes INTEGER NOT NULL);
                 CREATE INDEX IF NOT EXISTS revisions_path ON revisions (path, id);",
            )
            .map_err(err)?;
            self.open = Some(Open { repo, db });
        }
        Ok(self.open.as_mut().expect("opened above"))
    }

    /// Keep `text` as a version of `path`, unless it is the latest version
    /// already or too large. Returns the new revision's id.
    pub fn snapshot(
        &mut self,
        path: &Path,
        text: &str,
        cause: Cause,
    ) -> Result<Option<i64>, String> {
        if text.len() > MAX_FILE_BYTES {
            return Ok(None);
        }
        let o = self.open()?;
        let oid = o.repo.blob(text.as_bytes()).map_err(err)?.to_string();
        let latest: Option<String> =
            o.db.query_row(
                "SELECT oid FROM revisions WHERE path = ?1 ORDER BY id DESC LIMIT 1",
                [key(path)],
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?;
        if latest.as_deref() == Some(oid.as_str()) {
            return Ok(None);
        }
        o.db.execute(
            "INSERT INTO revisions (path, oid, at, cause, bytes) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![key(path), oid, now_ms(), cause.encode(), text.len() as i64],
        )
        .map_err(err)?;
        Ok(Some(o.db.last_insert_rowid()))
    }

    /// Whether history already has `text` as the latest version of `path`.
    pub fn is_latest(&mut self, path: &Path, text: &str) -> Result<bool, String> {
        let oid = Oid::hash_object(ObjectType::Blob, text.as_bytes()).map_err(err)?;
        let o = self.open()?;
        let latest: Option<String> =
            o.db.query_row(
                "SELECT oid FROM revisions WHERE path = ?1 ORDER BY id DESC LIMIT 1",
                [key(path)],
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?;
        Ok(latest.is_some_and(|l| l == oid.to_string()))
    }

    /// Versions of `path`, newest first.
    pub fn revisions(&mut self, path: &Path) -> Result<Vec<Revision>, String> {
        let o = self.open()?;
        let mut q = o
            .db
            .prepare("SELECT id, at, cause, bytes FROM revisions WHERE path = ?1 ORDER BY id DESC")
            .map_err(err)?;
        let rows = q
            .query_map([key(path)], |r| {
                Ok(Revision {
                    id: r.get(0)?,
                    at_ms: r.get(1)?,
                    cause: Cause::decode(&r.get::<_, String>(2)?),
                    bytes: usize::try_from(r.get::<_, i64>(3)?).unwrap_or(0),
                })
            })
            .map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    /// The text of a revision.
    pub fn read(&mut self, id: i64) -> Result<String, String> {
        let o = self.open()?;
        let oid: String =
            o.db.query_row("SELECT oid FROM revisions WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .optional()
            .map_err(err)?
            .ok_or_else(|| err("no such version"))?;
        let blob = o
            .repo
            .find_blob(Oid::from_str(&oid).map_err(err)?)
            .map_err(err)?;
        String::from_utf8(blob.content().to_vec()).map_err(|_| err("version is not UTF-8 text"))
    }

    /// Drop snapshots older than `keep_days`, then the oldest ones until the
    /// kept text is at most `max_bytes`; the newest version of each file is
    /// always kept. Blobs no snapshot uses any more are deleted. Returns how
    /// many snapshots went.
    pub fn prune(&mut self, keep_days: u32, max_bytes: u64) -> Result<usize, String> {
        let cutoff = now_ms() - i64::from(keep_days) * 86_400_000;
        let o = self.open()?;
        let tx = o.db.unchecked_transaction().map_err(err)?;
        // The newest revision of each file is never dropped.
        const NOT_LATEST: &str = "id NOT IN (SELECT MAX(id) FROM revisions GROUP BY path)";
        let mut dropped: Vec<String> = Vec::new();
        {
            let mut q = tx
                .prepare(&format!(
                    "SELECT oid FROM revisions WHERE at < ?1 AND {NOT_LATEST}"
                ))
                .map_err(err)?;
            let old = q
                .query_map([cutoff], |r| r.get::<_, String>(0))
                .map_err(err)?;
            for oid in old {
                dropped.push(oid.map_err(err)?);
            }
        }
        let mut count = tx
            .execute(
                &format!("DELETE FROM revisions WHERE at < ?1 AND {NOT_LATEST}"),
                [cutoff],
            )
            .map_err(err)?;
        loop {
            let total: i64 = tx
                .query_row("SELECT COALESCE(SUM(bytes), 0) FROM revisions", [], |r| {
                    r.get(0)
                })
                .map_err(err)?;
            if u64::try_from(total).unwrap_or(0) <= max_bytes {
                break;
            }
            let oldest: Option<(i64, String)> = tx
                .query_row(
                    &format!(
                        "SELECT id, oid FROM revisions WHERE {NOT_LATEST} ORDER BY id LIMIT 1"
                    ),
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()
                .map_err(err)?;
            let Some((id, oid)) = oldest else { break };
            tx.execute("DELETE FROM revisions WHERE id = ?1", [id])
                .map_err(err)?;
            dropped.push(oid);
            count += 1;
        }
        tx.commit().map_err(err)?;
        // Loose objects only (the private repo is never packed).
        dropped.sort();
        dropped.dedup();
        let objects = o.repo.path().join("objects");
        for oid in dropped {
            let used: bool =
                o.db.query_row(
                    "SELECT EXISTS (SELECT 1 FROM revisions WHERE oid = ?1)",
                    [&oid],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if !used && oid.len() > 2 {
                let _ = std::fs::remove_file(objects.join(&oid[..2]).join(&oid[2..]));
            }
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("daedalus-history-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn lazy_until_first_use() {
        let dir = tmp("lazy");
        let h = History::new(&dir);
        assert!(!h.is_open() && !dir.exists());
    }

    #[test]
    fn snapshots_dedupe_and_read_back() {
        let dir = tmp("snap");
        let mut h = History::new(&dir);
        let f = Path::new("/p/src/main.rs");
        let a = h.snapshot(f, "fn main() {}\n", Cause::BeforeSave).unwrap();
        assert!(a.is_some());
        assert_eq!(
            h.snapshot(f, "fn main() {}\n", Cause::Save).unwrap(),
            None,
            "same as latest"
        );
        let b = h
            .snapshot(
                f,
                "fn main() { run() }\n",
                Cause::Refactor("Rename a → b".into()),
            )
            .unwrap()
            .unwrap();
        assert!(h.is_latest(f, "fn main() { run() }\n").unwrap());
        let revs = h.revisions(f).unwrap();
        assert_eq!(revs.len(), 2);
        assert_eq!(revs[0].id, b);
        assert_eq!(revs[0].cause.label(), "Before Rename a → b");
        assert_eq!(h.read(a.unwrap()).unwrap(), "fn main() {}\n");
        assert!(h.revisions(Path::new("/p/other.rs")).unwrap().is_empty());
        assert!(h.read(9999).is_err());

        // Reopened from disk.
        drop(h);
        let mut h = History::new(&dir);
        assert_eq!(h.revisions(f).unwrap().len(), 2);
        assert!(
            h.snapshot(f, &"x".repeat(MAX_FILE_BYTES + 1), Cause::Save)
                .unwrap()
                .is_none()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prune_keeps_the_latest_of_each_file() {
        let dir = tmp("prune");
        let mut h = History::new(&dir);
        let (f, g) = (Path::new("/p/a.txt"), Path::new("/p/b.txt"));
        let first = h.snapshot(f, "one\n", Cause::Save).unwrap().unwrap();
        h.snapshot(f, "two\n", Cause::Save).unwrap();
        h.snapshot(g, "only\n", Cause::Save).unwrap();
        // Byte budget 0: everything but each file's newest goes.
        assert_eq!(h.prune(KEEP_DAYS, 0).unwrap(), 1);
        assert_eq!(h.revisions(f).unwrap().len(), 1);
        assert_eq!(h.revisions(g).unwrap().len(), 1);
        assert!(h.read(first).is_err());
        let oid = Oid::hash_object(ObjectType::Blob, b"one\n")
            .unwrap()
            .to_string();
        let loose = dir
            .join("objects.git/objects")
            .join(&oid[..2])
            .join(&oid[2..]);
        assert!(!loose.exists(), "unused blob deleted");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
