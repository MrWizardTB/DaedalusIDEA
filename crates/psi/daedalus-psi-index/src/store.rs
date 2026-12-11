//! SQLite persistence of a [`StubIndex`] at a caller-given path, so a
//! reopened project only parses the files that changed.

use std::path::{Path, PathBuf};

use daedalus_psi_core::{PsiKind, TextRange};
use rusqlite::{Connection, params};

use crate::index::StubIndex;
use crate::stub::{FileStamp, FileStubs, Stub};

pub use rusqlite::Error as StoreError;

/// Bump when the tables or the meaning of a stub change: an older store is
/// then emptied (re-indexed) instead of misread.
const SCHEMA: i32 = 1;

/// An open stub database.
pub struct StubStore {
    conn: Connection,
}

impl std::fmt::Debug for StubStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StubStore").finish_non_exhaustive()
    }
}

fn key(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

impl StubStore {
    /// Open (or create) the database at `path`; parent folders are created.
    pub fn open(path: &Path) -> Result<Self, StoreError> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        Self::init(Connection::open(path)?)
    }

    pub fn open_in_memory() -> Result<Self, StoreError> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> Result<Self, StoreError> {
        let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version != SCHEMA {
            conn.execute_batch(
                "DROP TABLE IF EXISTS stubs;
                 DROP TABLE IF EXISTS files;",
            )?;
        }
        conn.execute_batch(&format!(
            "PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             CREATE TABLE IF NOT EXISTS files (
                 path TEXT PRIMARY KEY,
                 language TEXT NOT NULL,
                 mtime INTEGER NOT NULL,
                 len INTEGER NOT NULL,
                 hash INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS stubs (
                 path TEXT NOT NULL,
                 ord INTEGER NOT NULL,
                 name TEXT NOT NULL,
                 kind TEXT NOT NULL,
                 start INTEGER NOT NULL,
                 end INTEGER NOT NULL,
                 name_start INTEGER NOT NULL,
                 name_end INTEGER NOT NULL,
                 line INTEGER NOT NULL,
                 container TEXT,
                 PRIMARY KEY (path, ord)
             );
             CREATE INDEX IF NOT EXISTS stubs_name ON stubs(name);
             PRAGMA user_version = {SCHEMA};"
        ))?;
        Ok(Self { conn })
    }

    /// Everything stored.
    pub fn load(&self) -> Result<StubIndex, StoreError> {
        let mut index = StubIndex::new();
        let mut files = self
            .conn
            .prepare("SELECT path, language, mtime, len, hash FROM files")?;
        let rows = files.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                FileStubs {
                    language: r.get(1)?,
                    stamp: FileStamp {
                        mtime_ns: r.get(2)?,
                        len: r.get::<_, i64>(3)? as u64,
                        hash: r.get::<_, i64>(4)? as u64,
                    },
                    stubs: Vec::new(),
                },
            ))
        })?;
        let mut all: std::collections::BTreeMap<String, FileStubs> = Default::default();
        for row in rows {
            let (p, f) = row?;
            all.insert(p, f);
        }
        let mut stubs = self.conn.prepare(
            "SELECT path, name, kind, start, end, name_start, name_end, line, container
             FROM stubs ORDER BY path, ord",
        )?;
        let rows = stubs.query_map([], |r| {
            let kind: String = r.get(2)?;
            Ok((
                r.get::<_, String>(0)?,
                Stub {
                    name: r.get(1)?,
                    kind: PsiKind::parse(&kind).unwrap_or(PsiKind::Other),
                    range: TextRange::new(r.get(3)?, r.get(4)?),
                    name_range: TextRange::new(r.get(5)?, r.get(6)?),
                    line: r.get(7)?,
                    container: r.get(8)?,
                },
            ))
        })?;
        for row in rows {
            let (p, s) = row?;
            if let Some(f) = all.get_mut(&p) {
                f.stubs.push(s);
            }
        }
        for (p, f) in all {
            index.set_file(PathBuf::from(p), f);
        }
        Ok(index)
    }

    /// Replace the stored index with `index` (one transaction).
    pub fn save(&mut self, index: &StubIndex) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        tx.execute_batch("DELETE FROM stubs; DELETE FROM files;")?;
        for (path, f) in index.files() {
            write_file(&tx, path, f)?;
        }
        tx.commit()
    }

    /// Store one file's stubs (incremental update).
    pub fn save_file(&mut self, path: &Path, stubs: &FileStubs) -> Result<(), StoreError> {
        let tx = self.conn.transaction()?;
        delete_file(&tx, path)?;
        write_file(&tx, path, stubs)?;
        tx.commit()
    }

    pub fn remove_file(&mut self, path: &Path) -> Result<(), StoreError> {
        delete_file(&self.conn, path)
    }
}

fn delete_file(conn: &Connection, path: &Path) -> Result<(), StoreError> {
    let k = key(path);
    conn.execute("DELETE FROM stubs WHERE path = ?1", [&k])?;
    conn.execute("DELETE FROM files WHERE path = ?1", [&k])?;
    Ok(())
}

fn write_file(conn: &Connection, path: &Path, f: &FileStubs) -> Result<(), StoreError> {
    let k = key(path);
    conn.execute(
        "INSERT INTO files (path, language, mtime, len, hash) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            k,
            f.language,
            f.stamp.mtime_ns,
            f.stamp.len as i64,
            f.stamp.hash as i64
        ],
    )?;
    let mut ins = conn.prepare_cached(
        "INSERT INTO stubs (path, ord, name, kind, start, end, name_start, name_end, line, container)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    for (i, s) in f.stubs.iter().enumerate() {
        ins.execute(params![
            k,
            i as i64,
            s.name,
            s.kind.as_str(),
            s.range.start,
            s.range.end,
            s.name_range.start,
            s.name_range.end,
            s.line,
            s.container
        ])?;
    }
    Ok(())
}

impl StubIndex {
    /// Load the index stored at `path` (empty when there is none).
    pub fn load(path: &Path) -> Result<StubIndex, StoreError> {
        StubStore::open(path)?.load()
    }

    /// Store the whole index at `path`.
    pub fn save(&self, path: &Path) -> Result<(), StoreError> {
        StubStore::open(path)?.save(self)
    }
}
