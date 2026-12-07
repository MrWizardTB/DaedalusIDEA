//! Progress and skills (`<data>/academy.db`, SQLite).
//!
//! - `tasks(id, course, stage)`: a stage is the task `<course>/<stage>`;
//!   Learn v4 tasks become `course = 'legacy-learn'`, `stage = '0'`.
//! - `concepts`, `task_concepts`: what a task practises.
//! - `stumbles(concept, mistake, count)`.
//! - `attempts(task, at, passed, cases_passed, cases_total, mistake)`: every Check.
//! - `progress(course, stage, done_at)`, `opened(course, stage, at)`: for the
//!   library (a tutorial is the course, a chapter the stage) and Continue.
//! - `migrations(name)`: one-time imports already done (Learn v4).
//!
//! Opened lazily, on the first Academy action; nothing here runs at start-up.

use std::collections::BTreeSet;
use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

pub struct Store {
    db: Connection,
}

/// One concept of the skill tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mastery {
    pub concept: String,
    pub language: String,
    /// Distinct tasks with this concept passed / tried.
    pub solved: u32,
    pub tried: u32,
    /// Most frequent mistake, and how often.
    pub stumble: Option<(String, u32)>,
}

/// What the Learn import found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Imported {
    pub tasks: usize,
    pub concepts: usize,
    pub attempts: usize,
    /// False when it had already run (nothing changed).
    pub ran: bool,
}

const LEARN_MIGRATION: &str = "learn-v4";

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

fn e(err: rusqlite::Error) -> String {
    format!("academy store: {err}")
}

impl Store {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|err| format!("{}: {err}", dir.display()))?;
        }
        Self::init(Connection::open(path).map_err(e)?)
    }

    pub fn in_memory() -> Result<Self, String> {
        Self::init(Connection::open_in_memory().map_err(e)?)
    }

    fn init(db: Connection) -> Result<Self, String> {
        // Daedalus HUB and the Academy may both run the Learn import at once:
        // the second waits, then its marker insert fails and rolls back.
        db.busy_timeout(std::time::Duration::from_secs(5))
            .map_err(e)?;
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE IF NOT EXISTS schema_version (version INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS migrations (name TEXT PRIMARY KEY, at INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS concepts (
                 id TEXT PRIMARY KEY, language TEXT NOT NULL DEFAULT '', name TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS tasks (
                 id TEXT PRIMARY KEY, course TEXT NOT NULL, stage TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS task_concepts (
                 task TEXT NOT NULL, concept TEXT NOT NULL, PRIMARY KEY (task, concept));
             CREATE TABLE IF NOT EXISTS stumbles (
                 concept TEXT NOT NULL, mistake TEXT NOT NULL, count INTEGER NOT NULL,
                 PRIMARY KEY (concept, mistake));
             CREATE TABLE IF NOT EXISTS attempts (
                 id INTEGER PRIMARY KEY, task TEXT NOT NULL, at INTEGER NOT NULL,
                 passed INTEGER NOT NULL, cases_passed INTEGER NOT NULL,
                 cases_total INTEGER NOT NULL, mistake TEXT);
             CREATE INDEX IF NOT EXISTS attempts_task ON attempts (task);
             CREATE TABLE IF NOT EXISTS progress (
                 course TEXT NOT NULL, stage TEXT NOT NULL, done_at INTEGER NOT NULL,
                 PRIMARY KEY (course, stage));
             CREATE TABLE IF NOT EXISTS opened (
                 course TEXT NOT NULL, stage TEXT NOT NULL, at INTEGER NOT NULL,
                 PRIMARY KEY (course, stage));
             INSERT INTO schema_version (version)
                 SELECT 1 WHERE NOT EXISTS (SELECT 1 FROM schema_version);",
        )
        .map_err(e)?;
        Ok(Self { db })
    }

    fn task_id(course: &str, stage: &str) -> String {
        format!("{course}/{stage}")
    }

    /// The learner opened a stage (for Resume Learning).
    pub fn opened(&self, course: &str, stage: &str) -> Result<(), String> {
        self.db
            .execute(
                // REPLACE gives the row a new rowid, which orders opens
                // within the same second.
                "INSERT OR REPLACE INTO opened (course, stage, at) VALUES (?1, ?2, ?3)",
                params![course, stage, now()],
            )
            .map(drop)
            .map_err(e)
    }

    /// Mark a chapter (stage) as read.
    pub fn complete(&self, course: &str, stage: &str) -> Result<(), String> {
        self.db
            .execute(
                "INSERT OR IGNORE INTO progress (course, stage, done_at) VALUES (?1, ?2, ?3)",
                params![course, stage, now()],
            )
            .map(drop)
            .map_err(e)
    }

    /// Store one Check of a stage.
    pub fn record(
        &self,
        course: &str,
        stage: &str,
        language: &str,
        concepts: &[String],
        passed: bool,
        mistake: Option<&str>,
    ) -> Result<(), String> {
        let task = Self::task_id(course, stage);
        let tx = self.db.unchecked_transaction().map_err(e)?;
        tx.execute(
            "INSERT OR IGNORE INTO tasks (id, course, stage) VALUES (?1, ?2, ?3)",
            params![task, course, stage],
        )
        .map_err(e)?;
        for c in concepts {
            tx.execute(
                "INSERT OR IGNORE INTO concepts (id, language, name) VALUES (?1, ?2, ?1)",
                params![c, language],
            )
            .map_err(e)?;
            tx.execute(
                "INSERT OR IGNORE INTO task_concepts (task, concept) VALUES (?1, ?2)",
                params![task, c],
            )
            .map_err(e)?;
            if let Some(m) = mistake {
                tx.execute(
                    "INSERT INTO stumbles (concept, mistake, count) VALUES (?1, ?2, 1)
                     ON CONFLICT (concept, mistake) DO UPDATE SET count = count + 1",
                    params![c, m],
                )
                .map_err(e)?;
            }
        }
        tx.execute(
            "INSERT INTO attempts (task, at, passed, cases_passed, cases_total, mistake)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)",
            params![task, now(), passed, i64::from(passed), mistake],
        )
        .map_err(e)?;
        if passed {
            tx.execute(
                "INSERT OR IGNORE INTO progress (course, stage, done_at) VALUES (?1, ?2, ?3)",
                params![course, stage, now()],
            )
            .map_err(e)?;
        }
        tx.commit().map_err(e)
    }

    /// Stages of `course` passed at least once.
    pub fn done(&self, course: &str) -> Result<BTreeSet<String>, String> {
        let mut q = self
            .db
            .prepare("SELECT stage FROM progress WHERE course = ?1")
            .map_err(e)?;
        let rows = q.query_map([course], |r| r.get(0)).map_err(e)?;
        rows.collect::<Result<_, _>>().map_err(e)
    }

    /// The stage opened most recently: (course, stage).
    pub fn resume(&self) -> Result<Option<(String, String)>, String> {
        self.db
            .query_row(
                "SELECT course, stage FROM opened WHERE course <> 'legacy-learn'
                 ORDER BY at DESC, rowid DESC LIMIT 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(e)
    }

    /// Every concept with its mastery, most practised first.
    pub fn mastery(&self) -> Result<Vec<Mastery>, String> {
        let mut q = self
            .db
            .prepare(
                "SELECT c.id, c.language,
                    (SELECT COUNT(DISTINCT a.task) FROM attempts a
                       JOIN task_concepts tc ON tc.task = a.task
                      WHERE tc.concept = c.id AND a.passed = 1),
                    (SELECT COUNT(DISTINCT a.task) FROM attempts a
                       JOIN task_concepts tc ON tc.task = a.task
                      WHERE tc.concept = c.id),
                    (SELECT s.mistake FROM stumbles s WHERE s.concept = c.id
                      ORDER BY s.count DESC, s.mistake LIMIT 1),
                    (SELECT s.count FROM stumbles s WHERE s.concept = c.id
                      ORDER BY s.count DESC, s.mistake LIMIT 1)
                 FROM concepts c",
            )
            .map_err(e)?;
        let rows = q
            .query_map([], |r| {
                let mistake: Option<String> = r.get(4)?;
                let count: Option<u32> = r.get(5)?;
                Ok(Mastery {
                    concept: r.get(0)?,
                    language: r.get(1)?,
                    solved: r.get(2)?,
                    tried: r.get(3)?,
                    stumble: mistake.zip(count),
                })
            })
            .map_err(e)?;
        let mut all: Vec<Mastery> = rows.collect::<Result<_, _>>().map_err(e)?;
        all.sort_by(|a, b| {
            b.tried
                .cmp(&a.tried)
                .then_with(|| a.concept.cmp(&b.concept))
        });
        Ok(all)
    }

    /// Import Daedalus Learn v4's `memory.db` (read-only; the file is never
    /// changed). Runs once, in one transaction; a second call does nothing.
    pub fn import_learn(&self, learn_db: &Path) -> Result<Imported, String> {
        let done: Option<i64> = self
            .db
            .query_row(
                "SELECT at FROM migrations WHERE name = ?1",
                [LEARN_MIGRATION],
                |r| r.get(0),
            )
            .optional()
            .map_err(e)?;
        if done.is_some() || !learn_db.is_file() {
            return Ok(Imported::default());
        }
        let src = Connection::open_with_flags(
            learn_db,
            rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .map_err(|err| format!("{}: {err}", learn_db.display()))?;
        let read = |sql: &str| -> rusqlite::Result<Vec<(String, String, i64)>> {
            let mut q = src.prepare(sql)?;
            let rows = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect()
        };
        let src_err = |err: rusqlite::Error| format!("{}: {err}", learn_db.display());
        let skills = read("SELECT name, '', 0 FROM nodes WHERE kind = 'skill'").map_err(src_err)?;
        let tasks = read("SELECT name, '', 0 FROM nodes WHERE kind = 'task'").map_err(src_err)?;
        let practises = read(
            "SELECT t.name, s.name, 0 FROM edges e
               JOIN nodes t ON t.id = e.src JOIN nodes s ON s.id = e.dst
              WHERE e.rel = 'practises'",
        )
        .map_err(src_err)?;
        let stumbles = read(
            "SELECT s.name, m.name, e.weight FROM edges e
               JOIN nodes s ON s.id = e.src JOIN nodes m ON m.id = e.dst
              WHERE e.rel = 'stumbled_on'",
        )
        .map_err(src_err)?;
        type Attempt = (String, i64, bool, i64, i64, Option<String>);
        let attempts: Vec<Attempt> = {
            let mut q = src
                .prepare("SELECT task, at, passed, cases_passed, cases_total, mistake FROM attempts ORDER BY id")
                .map_err(src_err)?;
            let rows = q
                .query_map([], |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                })
                .map_err(src_err)?;
            rows.collect::<Result<_, _>>().map_err(src_err)?
        };

        let tx = self.db.unchecked_transaction().map_err(e)?;
        for (name, _, _) in &skills {
            tx.execute(
                "INSERT OR IGNORE INTO concepts (id, language, name) VALUES (?1, '', ?1)",
                [name],
            )
            .map_err(e)?;
        }
        for (name, _, _) in &tasks {
            tx.execute(
                "INSERT OR IGNORE INTO tasks (id, course, stage) VALUES (?1, 'legacy-learn', '0')",
                [name],
            )
            .map_err(e)?;
        }
        for (task, skill, _) in &practises {
            tx.execute(
                "INSERT OR IGNORE INTO task_concepts (task, concept) VALUES (?1, ?2)",
                [task, skill],
            )
            .map_err(e)?;
        }
        for (skill, mistake, weight) in &stumbles {
            tx.execute(
                "INSERT INTO stumbles (concept, mistake, count) VALUES (?1, ?2, ?3)
                 ON CONFLICT (concept, mistake) DO UPDATE SET count = count + excluded.count",
                params![skill, mistake, weight],
            )
            .map_err(e)?;
        }
        for (task, at, passed, cp, ct, mistake) in &attempts {
            tx.execute(
                "INSERT INTO attempts (task, at, passed, cases_passed, cases_total, mistake)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![task, at, passed, cp, ct, mistake],
            )
            .map_err(e)?;
        }
        tx.execute(
            "INSERT INTO migrations (name, at) VALUES (?1, ?2)",
            params![LEARN_MIGRATION, now()],
        )
        .map_err(e)?;
        tx.commit().map_err(e)?;
        Ok(Imported {
            tasks: tasks.len(),
            concepts: skills.len(),
            attempts: attempts.len(),
            ran: true,
        })
    }
}

/// Import Daedalus Learn v4 progress (`learn_db`) into the Academy store in
/// `academy_data` (its `academy.db`), once. Without a Learn database nothing is
/// created. Daedalus HUB runs this; the Academy also runs it on first use.
pub fn migrate_learn(academy_data: &Path, learn_db: &Path) -> Result<Imported, String> {
    if !learn_db.is_file() {
        return Ok(Imported::default());
    }
    Store::open(&academy_data.join("academy.db"))?.import_learn(learn_db)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A v4 `memory.db` exactly as Daedalus Learn writes it.
    fn learn_db(path: &Path) {
        let db = Connection::open(path).unwrap();
        db.execute_batch(
            "CREATE TABLE nodes (id INTEGER PRIMARY KEY, kind TEXT NOT NULL, name TEXT NOT NULL, UNIQUE (kind, name));
             CREATE TABLE edges (src INTEGER NOT NULL, dst INTEGER NOT NULL, rel TEXT NOT NULL,
                                 weight INTEGER NOT NULL DEFAULT 1, PRIMARY KEY (src, dst, rel));
             CREATE TABLE attempts (id INTEGER PRIMARY KEY, task TEXT NOT NULL, at INTEGER NOT NULL,
                                    passed INTEGER NOT NULL, cases_passed INTEGER NOT NULL,
                                    cases_total INTEGER NOT NULL, mistake TEXT);
             INSERT INTO nodes (id, kind, name) VALUES (1, 'task', 'fizzbuzz'), (2, 'skill', 'loops'),
                                                       (3, 'mistake', 'off-by-one'), (4, 'task', 'sum');
             INSERT INTO edges VALUES (1, 2, 'practises', 1), (4, 2, 'practises', 1), (2, 3, 'stumbled_on', 3);
             INSERT INTO attempts (task, at, passed, cases_passed, cases_total, mistake)
                 VALUES ('fizzbuzz', 100, 0, 2, 5, 'off-by-one'), ('fizzbuzz', 200, 1, 5, 5, NULL),
                        ('sum', 300, 0, 0, 3, NULL);",
        )
        .unwrap();
    }

    #[test]
    fn records_progress_and_mastery() {
        let s = Store::in_memory().unwrap();
        let c = vec!["functions".to_owned()];
        s.opened("py", "one").unwrap();
        s.record("py", "one", "Python", &c, false, Some("syntax"))
            .unwrap();
        assert!(s.done("py").unwrap().is_empty());
        s.record("py", "one", "Python", &c, true, None).unwrap();
        s.record("py", "two", "Python", &c, false, None).unwrap();
        assert_eq!(s.done("py").unwrap(), BTreeSet::from(["one".to_owned()]));
        assert_eq!(s.resume().unwrap(), Some(("py".into(), "one".into())));
        let m = &s.mastery().unwrap()[0];
        assert_eq!((m.concept.as_str(), m.solved, m.tried), ("functions", 1, 2));
        assert_eq!(m.stumble, Some(("syntax".into(), 1)));
    }

    #[test]
    fn imports_learn_once_and_leaves_it_alone() {
        let dir = std::env::temp_dir().join(format!("academy-learn-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let learn = dir.join("memory.db");
        learn_db(&learn);
        let before = std::fs::read(&learn).unwrap();

        let s = Store::open(&dir.join("academy.db")).unwrap();
        let first = s.import_learn(&learn).unwrap();
        assert_eq!(
            first,
            Imported {
                tasks: 2,
                concepts: 1,
                attempts: 3,
                ran: true
            }
        );
        let m = &s.mastery().unwrap()[0];
        assert_eq!((m.concept.as_str(), m.solved, m.tried), ("loops", 1, 2));
        assert_eq!(m.stumble, Some(("off-by-one".into(), 3)));

        // Idempotent: a second run changes nothing.
        assert_eq!(s.import_learn(&learn).unwrap(), Imported::default());
        let count: i64 =
            s.db.query_row("SELECT COUNT(*) FROM attempts", [], |r| r.get(0))
                .unwrap();
        assert_eq!(count, 3);
        assert_eq!(
            std::fs::read(&learn).unwrap(),
            before,
            "Learn's file must not change"
        );
        // Legacy tasks never show as Resume Learning.
        assert_eq!(s.resume().unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn migrate_creates_nothing_without_learn() {
        let dir = std::env::temp_dir().join(format!("academy-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let r = migrate_learn(&dir.join("data"), &dir.join("learn/memory.db")).unwrap();
        assert!(!r.ran && !dir.join("data").exists());
        std::fs::create_dir_all(dir.join("learn")).unwrap();
        learn_db(&dir.join("learn/memory.db"));
        assert!(
            migrate_learn(&dir.join("data"), &dir.join("learn/memory.db"))
                .unwrap()
                .ran
        );
        assert!(
            !migrate_learn(&dir.join("data"), &dir.join("learn/memory.db"))
                .unwrap()
                .ran
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_learn_db_is_not_an_error() {
        let s = Store::in_memory().unwrap();
        assert_eq!(
            s.import_learn(Path::new("/nonexistent/memory.db")).unwrap(),
            Imported::default()
        );
    }
}
