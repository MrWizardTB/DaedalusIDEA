//! Databases for the Database tool window: SQLite files (rusqlite, SQLite
//! compiled in), MySQL / MariaDB servers (their command-line client, see
//! [`crate::mysql`]) and PostgreSQL (`psql`, see [`crate::postgres`]):
//! finding them, reading the schema, and running SQL with a row limit.
//! Also the console's helpers: the statement at the caret, sorting, and
//! copying results as CSV or Markdown.

use std::path::{Path, PathBuf};
#[cfg(feature = "database")]
use std::time::Instant;

#[cfg(feature = "database")]
use rusqlite::types::ValueRef;
#[cfg(feature = "database")]
use rusqlite::{Connection, OpenFlags};

/// Rows a query returns at most (the grid says when it cut more).
pub const ROW_LIMIT: usize = 1000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub name: String,
    pub ty: String,
    pub primary_key: bool,
    pub not_null: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Index {
    pub name: String,
    /// `a, b` in key order.
    pub columns: String,
    pub unique: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// Namespace (PostgreSQL schema); empty for SQLite and MySQL.
    pub schema: String,
    pub name: String,
    pub view: bool,
    pub columns: Vec<Column>,
    pub indexes: Vec<Index>,
    pub rows: Option<u64>,
}

impl Table {
    /// `schema.name`, or `name` without a schema (tree and expand keys).
    pub fn key(&self) -> String {
        if self.schema.is_empty() {
            self.name.clone()
        } else {
            format!("{}.{}", self.schema, self.name)
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Schema {
    pub tables: Vec<Table>,
    /// Engine and version, e.g. `SQLite 3.46.0`, `MySQL 8.4.2`.
    pub version: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
    /// More rows existed than [`ROW_LIMIT`].
    pub truncated: bool,
    /// Rows changed by INSERT / UPDATE / DELETE.
    pub affected: Option<usize>,
    pub statements: usize,
    pub elapsed_ms: u128,
}

/// A database the Database window can open.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DbTarget {
    Sqlite(PathBuf),
    MySql(crate::mysql::MySqlConn),
    Postgres(crate::postgres::PgConn),
}

impl DbTarget {
    /// Short name for the picker: the file relative to `root`, or
    /// `user@host:port/db`.
    pub fn label(&self, root: &Path) -> String {
        match self {
            Self::Sqlite(p) => p.strip_prefix(root).unwrap_or(p).display().to_string(),
            Self::MySql(c) => c.label(),
            Self::Postgres(c) => c.label(),
        }
    }

    /// Engine name for the connection list.
    pub fn engine(&self) -> &'static str {
        match self {
            Self::Sqlite(_) => "SQLite",
            Self::MySql(_) => "MySQL",
            Self::Postgres(_) => "PostgreSQL",
        }
    }

    /// `SELECT * FROM <table> LIMIT 100;`, quoted for this engine.
    pub fn select_all(&self, schema: &str, table: &str) -> String {
        match self {
            Self::Sqlite(_) => format!(
                "SELECT * FROM \"{}\" LIMIT 100;",
                table.replace('"', "\"\"")
            ),
            Self::MySql(_) => crate::mysql::select_all(table),
            Self::Postgres(_) => crate::postgres::select_all(schema, table),
        }
    }
}

/// SQLite files under `root` and the ones added by hand, then the `.env`
/// connection and the saved MySQL and PostgreSQL ones.
pub fn targets(root: Option<&Path>, cfg: &crate::config::DatabaseConfig) -> Vec<DbTarget> {
    let mut out: Vec<DbTarget> = root
        .map(find)
        .unwrap_or_default()
        .into_iter()
        .chain(cfg.sqlite.iter().filter(|p| p.is_file()).cloned())
        .map(DbTarget::Sqlite)
        .collect();
    out.dedup();
    let saved = &cfg.mysql;
    let env = root.and_then(crate::mysql::from_env);
    if let Some(c) = &env {
        out.push(DbTarget::MySql(c.clone()));
    }
    for c in saved {
        if !env.as_ref().is_some_and(|e| e.same_place(c)) {
            out.push(DbTarget::MySql(c.clone()));
        }
    }
    out.extend(cfg.postgres.iter().cloned().map(DbTarget::Postgres));
    out
}

pub fn schema(target: &DbTarget) -> Result<Schema, String> {
    match target {
        DbTarget::Sqlite(p) => sqlite_schema(p),
        DbTarget::MySql(c) => crate::mysql::schema(c),
        DbTarget::Postgres(c) => crate::postgres::schema(c),
    }
}

pub fn run(target: &DbTarget, sql: &str) -> Result<QueryResult, String> {
    match target {
        DbTarget::Sqlite(p) => sqlite_run(p, sql),
        DbTarget::MySql(c) => crate::mysql::run(c, sql),
        DbTarget::Postgres(c) => crate::postgres::run(c, sql),
    }
}

/// Whether `path` starts with the SQLite file header.
pub fn is_sqlite(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 16];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && &head == b"SQLite format 3\0"
}

/// SQLite files under `root` (a few levels deep, skipping build output).
pub fn find(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(root.to_path_buf(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in rd.flatten() {
            let p = e.path();
            let name = e.file_name().to_string_lossy().into_owned();
            let is_dir = e.file_type().map(|t| t.is_dir()).unwrap_or(false);
            if is_dir {
                if depth < 4
                    && !name.starts_with('.')
                    && !crate::project::SKIPPED_DIRS.contains(&name.as_str())
                {
                    stack.push((p, depth + 1));
                }
                continue;
            }
            let ext = p
                .extension()
                .and_then(|x| x.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if matches!(ext.as_str(), "sqlite" | "sqlite3" | "db" | "db3") && is_sqlite(&p) {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

#[cfg(feature = "database")]
fn open(path: &Path) -> Result<Connection, String> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .map_err(|e| e.to_string())
}

#[cfg(feature = "database")]
fn quote_ident(s: &str) -> String {
    format!("\"{}\"", s.replace('"', "\"\""))
}

#[cfg(feature = "database")]
pub fn sqlite_schema(path: &Path) -> Result<Schema, String> {
    let conn = open(path)?;
    let version: String = conn
        .query_row("select sqlite_version()", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "select name, type from sqlite_master \
             where type in ('table','view') and name not like 'sqlite_%' order by name",
        )
        .map_err(|e| e.to_string())?;
    let names: Vec<(String, String)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    let mut tables = Vec::new();
    for (name, kind) in names {
        let mut info = conn
            .prepare(&format!("pragma table_info({})", quote_ident(&name)))
            .map_err(|e| e.to_string())?;
        let columns: Vec<Column> = info
            .query_map([], |r| {
                Ok(Column {
                    name: r.get(1)?,
                    ty: r.get::<_, String>(2).unwrap_or_default(),
                    not_null: r.get::<_, i64>(3).unwrap_or(0) != 0,
                    primary_key: r.get::<_, i64>(5).unwrap_or(0) != 0,
                })
            })
            .map_err(|e| e.to_string())?
            .flatten()
            .collect();
        // Counting a huge table is slow; views may be expensive too.
        let rows = (kind == "table")
            .then(|| {
                conn.query_row(
                    &format!(
                        "select count(*) from (select 1 from {} limit 100001)",
                        quote_ident(&name)
                    ),
                    [],
                    |r| r.get::<_, i64>(0),
                )
                .ok()
                .map(|n| n as u64)
            })
            .flatten();
        let mut indexes = Vec::new();
        if let Ok(mut il) = conn.prepare(&format!("pragma index_list({})", quote_ident(&name))) {
            let list: Vec<(String, bool)> = il
                .query_map([], |r| {
                    Ok((r.get::<_, String>(1)?, r.get::<_, i64>(2)? != 0))
                })
                .map(|m| m.flatten().collect())
                .unwrap_or_default();
            for (iname, unique) in list {
                let cols: Vec<String> = conn
                    .prepare(&format!("pragma index_info({})", quote_ident(&iname)))
                    .and_then(|mut s| {
                        s.query_map([], |r| r.get::<_, Option<String>>(2))
                            .map(|m| m.flatten().flatten().collect())
                    })
                    .unwrap_or_default();
                indexes.push(Index {
                    name: iname,
                    columns: cols.join(", "),
                    unique,
                });
            }
        }
        tables.push(Table {
            schema: String::new(),
            name,
            view: kind == "view",
            columns,
            indexes,
            rows,
        });
    }
    Ok(Schema {
        tables,
        version: format!("SQLite {version}"),
    })
}

/// Char ranges of the statements in `sql` (trimmed, without the `;`),
/// split at `;` outside quotes and `--` comments.
pub fn statement_ranges(sql: &str) -> Vec<std::ops::Range<usize>> {
    let chars: Vec<char> = sql.chars().collect();
    let mut out = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    let mut i = 0;
    let push = |s: usize, e: usize, out: &mut Vec<std::ops::Range<usize>>| {
        let mut s = s;
        let mut e = e;
        while s < e && chars[s].is_whitespace() {
            s += 1;
        }
        while e > s && chars[e - 1].is_whitespace() {
            e -= 1;
        }
        if s < e {
            out.push(s..e);
        }
    };
    while i < chars.len() {
        let c = chars[i];
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => {}
            None if matches!(c, '\'' | '"' | '`') => quote = Some(c),
            None if c == '-' && chars.get(i + 1) == Some(&'-') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            None if c == ';' => {
                push(start, i, &mut out);
                start = i + 1;
            }
            None => {}
        }
        i += 1;
    }
    push(start, chars.len(), &mut out);
    // A statement that is only a comment is no statement.
    out.retain(|r| {
        chars[r.clone()]
            .iter()
            .collect::<String>()
            .lines()
            .any(|l| !l.trim().is_empty() && !l.trim_start().starts_with("--"))
    });
    out
}

/// The statement under the caret (`caret` in chars), as Ctrl+Enter runs
/// it: the one containing it, else the nearest one before it.
pub fn statement_at(sql: &str, caret: usize) -> Option<String> {
    let ranges = statement_ranges(sql);
    let pick = ranges
        .iter()
        .find(|r| caret >= r.start && caret <= r.end)
        .or_else(|| ranges.iter().rev().find(|r| r.end <= caret))
        .or_else(|| ranges.first())?;
    Some(sql.chars().skip(pick.start).take(pick.len()).collect())
}

/// Sort rows by column `col`: numbers by value, NULL last, text without case.
pub fn sort_rows(rows: &mut [Vec<String>], col: usize, descending: bool) {
    use std::cmp::Ordering;
    let key = |r: &Vec<String>| r.get(col).cloned().unwrap_or_default();
    rows.sort_by(|a, b| {
        let (x, y) = (key(a), key(b));
        let ord = match (x == "NULL", y == "NULL") {
            (true, true) => return Ordering::Equal,
            (true, false) => return Ordering::Greater,
            (false, true) => return Ordering::Less,
            _ => match (x.parse::<f64>(), y.parse::<f64>()) {
                (Ok(a), Ok(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
                _ => x.to_lowercase().cmp(&y.to_lowercase()),
            },
        };
        if descending { ord.reverse() } else { ord }
    });
}

/// RFC 4180 CSV: fields with `,` `"` or line breaks are quoted.
pub fn to_csv(r: &QueryResult) -> String {
    let field = |s: &str| {
        if s.contains([',', '"', '\n', '\r']) {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_owned()
        }
    };
    let line = |cells: &[String]| cells.iter().map(|c| field(c)).collect::<Vec<_>>().join(",");
    let mut out = line(&r.columns);
    out.push('\n');
    for row in &r.rows {
        out.push_str(&line(row));
        out.push('\n');
    }
    out
}

/// A Markdown pipe table (`|` escaped, line breaks as `<br>`).
pub fn to_markdown(r: &QueryResult) -> String {
    let cell = |s: &str| {
        s.replace('|', "\\|")
            .replace("\r\n", "<br>")
            .replace('\n', "<br>")
    };
    let line = |cells: &[String]| {
        format!(
            "| {} |",
            cells
                .iter()
                .map(|c| cell(c))
                .collect::<Vec<_>>()
                .join(" | ")
        )
    };
    let mut out = line(&r.columns);
    out.push('\n');
    out.push_str(&format!("|{}\n", " --- |".repeat(r.columns.len())));
    for row in &r.rows {
        out.push_str(&line(row));
        out.push('\n');
    }
    out
}

/// Split SQL into statements at `;` outside quotes and comments.
pub fn split_statements(sql: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = sql.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(c) = chars.next() {
        match (quote, c) {
            (Some(q), _) if c == q => {
                quote = None;
                cur.push(c);
            }
            (Some(_), _) => cur.push(c),
            (None, '\'' | '"' | '`') => {
                quote = Some(c);
                cur.push(c);
            }
            (None, '-') if chars.peek() == Some(&'-') => {
                // Line comment.
                for c in chars.by_ref() {
                    if c == '\n' {
                        cur.push('\n');
                        break;
                    }
                }
            }
            (None, ';') => {
                if !cur.trim().is_empty() {
                    out.push(cur.trim().to_owned());
                }
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_owned());
    }
    out
}

#[cfg(feature = "database")]
fn cell(v: ValueRef<'_>) -> String {
    match v {
        ValueRef::Null => "NULL".into(),
        ValueRef::Integer(i) => i.to_string(),
        ValueRef::Real(f) => {
            let s = format!("{f}");
            if s.contains('.') || s.contains('e') || s.contains("inf") || s.contains("NaN") {
                s
            } else {
                format!("{s}.0")
            }
        }
        ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
        ValueRef::Blob(b) => format!("<blob {} bytes>", b.len()),
    }
}

/// Run every statement; the last one that returns rows fills the grid.
#[cfg(feature = "database")]
pub fn sqlite_run(path: &Path, sql: &str) -> Result<QueryResult, String> {
    let conn = open(path)?;
    let started = Instant::now();
    let statements = split_statements(sql);
    if statements.is_empty() {
        return Err("Nothing to run".into());
    }
    let mut result = QueryResult {
        statements: statements.len(),
        ..Default::default()
    };
    let mut affected = 0usize;
    let mut wrote = false;
    for (i, s) in statements.iter().enumerate() {
        let mut stmt = conn
            .prepare(s)
            .map_err(|e| format!("Statement {}: {e}", i + 1))?;
        if stmt.column_count() > 0 {
            let columns: Vec<String> = stmt.column_names().map(str::to_owned).collect();
            let n = columns.len();
            let mut rows = Vec::new();
            let mut truncated = false;
            let mut q = stmt
                .query([])
                .map_err(|e| format!("Statement {}: {e}", i + 1))?;
            while let Some(r) = q.next().map_err(|e| format!("Statement {}: {e}", i + 1))? {
                if rows.len() == ROW_LIMIT {
                    truncated = true;
                    break;
                }
                rows.push(
                    (0..n)
                        .map(|c| r.get_ref(c).map(cell).unwrap_or_default())
                        .collect(),
                );
            }
            result.columns = columns;
            result.rows = rows;
            result.truncated = truncated;
        } else {
            affected += stmt
                .execute([])
                .map_err(|e| format!("Statement {}: {e}", i + 1))?;
            wrote = true;
        }
    }
    if wrote {
        result.affected = Some(affected);
    }
    result.elapsed_ms = started.elapsed().as_millis();
    Ok(result)
}

/// Editions without the Database window leave SQLite out of the binary.
#[cfg(not(feature = "database"))]
pub fn sqlite_schema(_path: &Path) -> Result<Schema, String> {
    Err(NOT_BUILT.into())
}

#[cfg(not(feature = "database"))]
pub fn sqlite_run(_path: &Path, _sql: &str) -> Result<QueryResult, String> {
    Err(NOT_BUILT.into())
}

#[cfg(not(feature = "database"))]
const NOT_BUILT: &str = "SQLite support is not built into this edition";

#[cfg(all(test, feature = "database"))]
mod tests {
    use super::*;

    fn sample(dir: &Path) -> PathBuf {
        std::fs::create_dir_all(dir.join("data")).unwrap();
        let p = dir.join("data/maze.sqlite");
        let c = Connection::open(&p).unwrap();
        c.execute_batch(
            "create table mazes (id integer primary key, width int not null, height int, seed int);
             create table runs (id integer primary key, seed int, steps int, duration real);
             insert into runs (seed, steps, duration) values (42, 187, 1.4), (7, 164, 1.1), (3, 99, 0.5);
             create view long_runs as select * from runs where steps > 100;",
        )
        .unwrap();
        p
    }

    #[test]
    fn finds_schema_and_runs_queries() {
        let dir = std::env::temp_dir().join(format!("daedalus-db-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let db = sample(&dir);
        std::fs::write(dir.join("fake.db"), "not sqlite").unwrap();
        assert_eq!(
            find(&dir),
            std::slice::from_ref(&db),
            "only real SQLite files"
        );

        let s = sqlite_schema(&db).unwrap();
        let names: Vec<&str> = s.tables.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["long_runs", "mazes", "runs"]);
        let mazes = &s.tables[1];
        assert_eq!(
            mazes
                .columns
                .iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>(),
            ["id", "width", "height", "seed"]
        );
        assert!(mazes.columns[0].primary_key && mazes.columns[1].not_null);
        assert_eq!(s.tables[2].rows, Some(3));
        assert!(s.tables[0].view && s.tables[0].rows.is_none());

        let r = sqlite_run(
            &db,
            "SELECT id, seed, steps, duration FROM runs WHERE steps > 100 ORDER BY steps DESC;",
        )
        .unwrap();
        assert_eq!(r.columns, ["id", "seed", "steps", "duration"]);
        assert_eq!(
            r.rows,
            [["1", "42", "187", "1.4"], ["2", "7", "164", "1.1"]]
        );
        assert_eq!(r.affected, None);

        let r = sqlite_run(&db, "insert into mazes (width, height, seed) values (64, 48, 42); -- a comment; here\n update runs set steps = steps + 1 where seed = 'x;y'; select count(*) as n from mazes").unwrap();
        assert_eq!(r.statements, 3);
        assert_eq!(r.affected, Some(1));
        assert_eq!(r.rows, [["1"]]);

        let e = sqlite_run(&db, "select * from nowhere").unwrap_err();
        assert!(e.contains("no such table"), "{e}");
        assert_eq!(
            split_statements("select ';'; select 2;"),
            ["select ';'", "select 2"]
        );
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod console_tests {
    use super::*;

    #[test]
    fn statement_at_the_caret() {
        let sql = "select 1;\n-- note; not a split\nselect ';' as x;\n\nupdate t set a = 2";
        assert_eq!(statement_at(sql, 3).as_deref(), Some("select 1"));
        // On the `;` itself, and in the comment line before the second.
        assert_eq!(statement_at(sql, 8).as_deref(), Some("select 1"));
        let second = sql.find("select '").unwrap();
        assert_eq!(
            statement_at(sql, second + 4).as_deref(),
            Some("-- note; not a split\nselect ';' as x")
        );
        // In the blank line after it: the statement before.
        let blank = sql.find("\n\n").unwrap() + 1;
        assert_eq!(
            statement_at(sql, blank).as_deref(),
            Some("-- note; not a split\nselect ';' as x")
        );
        let end = sql.chars().count();
        assert_eq!(
            statement_at(sql, end).as_deref(),
            Some("update t set a = 2")
        );
        assert_eq!(statement_at("  ;  -- only\n", 1), None);
        assert_eq!(statement_ranges("a;b;;c").len(), 3);
    }

    #[test]
    fn sorting_and_export() {
        let mut rows: Vec<Vec<String>> = [["10", "b"], ["9", "A"], ["NULL", "c"], ["100", "a"]]
            .iter()
            .map(|r| r.iter().map(|s| s.to_string()).collect())
            .collect();
        sort_rows(&mut rows, 0, false);
        let col: Vec<&str> = rows.iter().map(|r| r[0].as_str()).collect();
        assert_eq!(col, ["9", "10", "100", "NULL"], "numeric, NULL last");
        sort_rows(&mut rows, 1, true);
        assert_eq!(rows[0][1], "c");
        let r = QueryResult {
            columns: vec!["id".into(), "note".into()],
            rows: vec![
                vec!["1".into(), "a,\"b\"".into()],
                vec!["2".into(), "x|y\nz".into()],
            ],
            ..Default::default()
        };
        assert_eq!(to_csv(&r), "id,note\n1,\"a,\"\"b\"\"\"\n2,\"x|y\nz\"\n");
        assert_eq!(
            to_markdown(&r),
            "| id | note |\n| --- | --- |\n| 1 | a,\"b\" |\n| 2 | x\\|y<br>z |\n"
        );
    }
}
