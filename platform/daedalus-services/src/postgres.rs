//! PostgreSQL for the Database tool window, through the `psql` client on
//! PATH (no driver compiled in, nothing downloaded).
//!
//! - SQL goes to `psql -X --csv -v ON_ERROR_STOP=1 -f -` on stdin; after
//!   every statement an `\echo` marker splits the output back into
//!   statements (CSV result sets or command tags such as `INSERT 0 3`).
//! - The password reaches `psql` through `PGPASSWORD` in its own
//!   environment only: typed for this session, or read from the
//!   environment variable the connection names. It is never saved;
//!   `~/.pgpass` works as usual. `-w` makes psql fail instead of prompting.

use std::io::{Read, Write};
use std::process::Stdio;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::database::{Column, Index, QueryResult, ROW_LIMIT, Schema, Table, split_statements};

const MAX_OUTPUT: u64 = 64 << 20;
const MARKER: &str = "__daedalus_end_";

/// One PostgreSQL server and database.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(default)]
pub struct PgConn {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub database: String,
    /// Name of an environment variable holding the password (saved; the
    /// password itself never is).
    pub password_env: String,
    /// Typed for this session only.
    #[serde(skip)]
    pub password: Option<String>,
}

impl Default for PgConn {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".into(),
            port: 5432,
            user: "postgres".into(),
            database: "postgres".into(),
            password_env: String::new(),
            password: None,
        }
    }
}

impl PgConn {
    /// `postgres://user@host:port/database`.
    pub fn label(&self) -> String {
        format!(
            "pg {}@{}:{}/{}",
            self.user, self.host, self.port, self.database
        )
    }

    pub fn same_place(&self, o: &Self) -> bool {
        self.host == o.host
            && self.port == o.port
            && self.user == o.user
            && self.database == o.database
    }

    /// No option-like values, no control characters, a plain variable name.
    pub fn validate(&self) -> Result<(), String> {
        let bad = |s: &str| s.starts_with('-') || s.chars().any(|c| c.is_control());
        if self.host.trim().is_empty() || bad(&self.host) || self.host.contains(char::is_whitespace)
        {
            return Err("Host is not valid".into());
        }
        if self.port == 0 {
            return Err("Port is not valid".into());
        }
        if self.user.is_empty() || bad(&self.user) {
            return Err("User is not valid".into());
        }
        if self.database.is_empty() || bad(&self.database) {
            return Err("Database name is not valid".into());
        }
        if !self
            .password_env
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(
                "The password variable must be a plain name such as PGPASSWORD_SHOP".into(),
            );
        }
        Ok(())
    }

    /// The password for this run: typed, else the named variable.
    fn password(&self) -> Option<String> {
        self.password.clone().or_else(|| {
            (!self.password_env.is_empty())
                .then(|| std::env::var(&self.password_env).ok())
                .flatten()
        })
    }
}

pub fn client() -> Option<String> {
    crate::lsp::which("psql")
}

/// Parse CSV (RFC 4180: quoted fields, doubled quotes, newlines inside
/// quotes) into records.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut out = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut was_quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
            continue;
        }
        match c {
            '"' => {
                quoted = true;
                was_quoted = true;
            }
            ',' => {
                row.push(std::mem::take(&mut field));
                was_quoted = false;
            }
            '\r' if chars.peek() == Some(&'\n') => {}
            '\n' => {
                row.push(std::mem::take(&mut field));
                out.push(std::mem::take(&mut row));
                was_quoted = false;
            }
            _ => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() || was_quoted {
        row.push(field);
        out.push(row);
    }
    out
}

#[derive(Debug, Default, PartialEq, Eq)]
struct StmtOutput {
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
    truncated: bool,
    /// Rows changed (from the command tag), when it says.
    affected: Option<usize>,
}

/// Whether a statement returns rows (its output is CSV, not a tag).
fn returns_rows(stmt: &str) -> bool {
    let first = stmt
        .trim_start_matches(|c: char| c.is_whitespace() || c == '(')
        .split(|c: char| !c.is_ascii_alphabetic())
        .next()
        .unwrap_or("")
        .to_ascii_uppercase();
    matches!(
        first.as_str(),
        "SELECT" | "WITH" | "VALUES" | "SHOW" | "TABLE" | "EXPLAIN"
    ) || stmt.to_ascii_uppercase().contains(" RETURNING ")
}

/// `INSERT 0 3` → 3, `UPDATE 2` → 2, `CREATE TABLE` → 0.
fn tag_count(tag: &str) -> usize {
    tag.split_whitespace()
        .last()
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

fn script(statements: &[String]) -> String {
    let mut s = String::new();
    for (i, st) in statements.iter().enumerate() {
        s.push_str(st);
        s.push_str(&format!("\n;\n\\echo {MARKER}{}\n", i + 1));
    }
    s
}

fn parse_output(out: &str, statements: &[String]) -> Vec<StmtOutput> {
    let mut done = Vec::new();
    let mut block = String::new();
    for line in out.split_inclusive('\n') {
        let l = line.trim_end_matches(['\n', '\r']);
        if l.starts_with(MARKER) && l[MARKER.len()..].bytes().all(|b| b.is_ascii_digit()) {
            let stmt = statements.get(done.len()).map(String::as_str).unwrap_or("");
            let mut s = StmtOutput::default();
            if returns_rows(stmt) {
                let mut recs = parse_csv(&block);
                // A RETURNING query also prints its tag after the rows.
                if stmt.to_ascii_uppercase().contains(" RETURNING ")
                    && let Some(last) = recs.last()
                    && last.len() == 1
                    && last[0]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_ascii_uppercase())
                {
                    s.affected = Some(tag_count(&last[0]));
                    recs.pop();
                }
                if !recs.is_empty() {
                    s.columns = recs.remove(0);
                    s.truncated = recs.len() > ROW_LIMIT;
                    recs.truncate(ROW_LIMIT);
                    s.rows = recs;
                }
            } else {
                let tag = block
                    .lines()
                    .rev()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("");
                s.affected = Some(tag_count(tag));
            }
            done.push(s);
            block.clear();
        } else {
            block.push_str(line);
        }
    }
    done
}

/// `psql:<stdin>:3: ERROR:  relation "x" does not exist` → the message.
fn error_message(stderr: &str, completed: usize) -> String {
    let line = stderr
        .lines()
        .find(|l| l.contains("ERROR:") || l.contains("FATAL:"))
        .or_else(|| stderr.lines().find(|l| !l.trim().is_empty()))
        .unwrap_or("psql failed");
    let msg = line
        .split_once("ERROR:")
        .or_else(|| line.split_once("FATAL:"))
        .map(|(_, m)| m.trim().to_owned())
        .unwrap_or_else(|| line.trim().to_owned());
    if line.contains("ERROR:") {
        format!("Statement {}: {msg}", completed + 1)
    } else {
        msg
    }
}

fn exec(c: &PgConn, statements: &[String]) -> Result<Vec<StmtOutput>, String> {
    c.validate()?;
    let exe = client().ok_or(
        "No PostgreSQL client on PATH: install `psql` (e.g. apt install postgresql-client)",
    )?;
    let mut cmd = crate::lsp::tool_command(exe);
    cmd.args([
        "-X",
        "-w",
        "--csv",
        "-P",
        "null=NULL",
        "-v",
        "ON_ERROR_STOP=1",
        "-f",
        "-",
    ])
    .arg("-h")
    .arg(&c.host)
    .arg("-p")
    .arg(c.port.to_string())
    .arg("-U")
    .arg(&c.user)
    .arg("-d")
    .arg(&c.database)
    .env("PGCONNECT_TIMEOUT", "10")
    .env("PGAPPNAME", "Daedalus DB")
    .env_remove("PGPASSWORD");
    if let Some(p) = c.password() {
        cmd.env("PGPASSWORD", p);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("psql: {e}"))?;
    let input = script(statements);
    let mut stdin = child.stdin.take().ok_or("psql: no stdin")?;
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(input.as_bytes());
    });
    let mut stderr = child.stderr.take().ok_or("psql: no stderr")?;
    let err_reader = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = (&mut stderr).take(1 << 20).read_to_string(&mut s);
        s
    });
    let mut out = Vec::new();
    if let Some(stdout) = child.stdout.take() {
        let _ = stdout.take(MAX_OUTPUT).read_to_end(&mut out);
    }
    let _ = writer.join();
    let status = child.wait().map_err(|e| format!("psql: {e}"))?;
    let err = err_reader.join().unwrap_or_default();
    let parsed = parse_output(&String::from_utf8_lossy(&out), statements);
    if !status.success() {
        return Err(error_message(&err, parsed.len()));
    }
    Ok(parsed)
}

/// Run every statement; the last one that returns rows fills the grid.
pub fn run(c: &PgConn, sql: &str) -> Result<QueryResult, String> {
    let started = Instant::now();
    let statements = split_statements(sql);
    if statements.is_empty() {
        return Err("Nothing to run".into());
    }
    let outs = exec(c, &statements)?;
    let mut result = QueryResult {
        statements: statements.len(),
        elapsed_ms: started.elapsed().as_millis(),
        ..Default::default()
    };
    let mut affected = None::<usize>;
    for o in outs {
        if !o.columns.is_empty() {
            result.columns = o.columns;
            result.rows = o.rows;
            result.truncated = o.truncated;
        }
        if let Some(n) = o.affected {
            *affected.get_or_insert(0) += n;
        }
    }
    result.affected = affected;
    Ok(result)
}

const SCHEMA_SQL: [&str; 4] = [
    "SELECT version()",
    "SELECT table_schema, table_name, table_type FROM information_schema.tables \
     WHERE table_schema NOT IN ('pg_catalog', 'information_schema') \
     AND table_schema NOT LIKE 'pg_toast%' ORDER BY 1, 2",
    "SELECT c.table_schema, c.table_name, c.column_name, c.data_type, c.is_nullable, \
     CASE WHEN EXISTS (SELECT 1 FROM information_schema.table_constraints tc \
       JOIN information_schema.key_column_usage k ON k.constraint_name = tc.constraint_name \
       AND k.table_schema = tc.table_schema AND k.table_name = tc.table_name \
       WHERE tc.constraint_type = 'PRIMARY KEY' AND tc.table_schema = c.table_schema \
       AND tc.table_name = c.table_name AND k.column_name = c.column_name) THEN 'PRI' ELSE '' END \
     FROM information_schema.columns c \
     WHERE c.table_schema NOT IN ('pg_catalog', 'information_schema') \
     ORDER BY c.table_schema, c.table_name, c.ordinal_position",
    "SELECT schemaname, tablename, indexname, indexdef FROM pg_indexes \
     WHERE schemaname NOT IN ('pg_catalog', 'information_schema') ORDER BY 1, 2, 3",
];

/// Schemas, tables and views of the database, with columns and indexes.
pub fn schema(c: &PgConn) -> Result<Schema, String> {
    let statements: Vec<String> = SCHEMA_SQL.iter().map(|s| (*s).to_owned()).collect();
    let outs = exec(c, &statements)?;
    Ok(schema_from(&outs))
}

/// `CREATE UNIQUE INDEX x ON public.t USING btree (a, b)` → (`a, b`, unique).
fn index_columns(def: &str) -> (String, bool) {
    let unique = def.to_ascii_uppercase().starts_with("CREATE UNIQUE");
    let cols = def
        .rfind('(')
        .and_then(|i| def[i + 1..].split(')').next())
        .unwrap_or("")
        .to_owned();
    (cols, unique)
}

fn schema_from(outs: &[StmtOutput]) -> Schema {
    let version = outs
        .first()
        .and_then(|o| o.rows.first())
        .and_then(|r| r.first())
        .map(|v| v.split(" on ").next().unwrap_or(v).to_owned())
        .unwrap_or_default();
    let mut tables: Vec<Table> = outs
        .get(1)
        .map(|o| {
            o.rows
                .iter()
                .filter(|r| r.len() >= 3)
                .map(|r| Table {
                    schema: r[0].clone(),
                    name: r[1].clone(),
                    view: r[2].contains("VIEW"),
                    ..Default::default()
                })
                .collect()
        })
        .unwrap_or_default();
    let mut find = |s: &str, t: &str| tables.iter_mut().position(|x| x.schema == s && x.name == t);
    let mut cols = Vec::new();
    if let Some(o) = outs.get(2) {
        for r in o.rows.iter().filter(|r| r.len() >= 6) {
            if let Some(i) = find(&r[0], &r[1]) {
                cols.push((
                    i,
                    Column {
                        name: r[2].clone(),
                        ty: r[3].clone(),
                        not_null: r[4] == "NO",
                        primary_key: r[5] == "PRI",
                    },
                ));
            }
        }
    }
    let mut idx = Vec::new();
    if let Some(o) = outs.get(3) {
        for r in o.rows.iter().filter(|r| r.len() >= 4) {
            if let Some(i) = find(&r[0], &r[1]) {
                let (columns, unique) = index_columns(&r[3]);
                idx.push((
                    i,
                    Index {
                        name: r[2].clone(),
                        columns,
                        unique,
                    },
                ));
            }
        }
    }
    for (i, c) in cols {
        tables[i].columns.push(c);
    }
    for (i, x) in idx {
        tables[i].indexes.push(x);
    }
    Schema {
        tables,
        version: if version.is_empty() {
            "PostgreSQL".into()
        } else {
            version
        },
    }
}

/// `SELECT * FROM "schema"."table" LIMIT 100;`, quotes doubled.
pub fn select_all(schema: &str, table: &str) -> String {
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    if schema.is_empty() {
        format!("SELECT * FROM {} LIMIT 100;", q(table))
    } else {
        format!("SELECT * FROM {}.{} LIMIT 100;", q(schema), q(table))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_with_quotes_and_newlines() {
        let r = parse_csv("id,name\n1,\"a, \"\"b\"\"\"\n2,\"two\nlines\"\n3,\n");
        assert_eq!(r.len(), 4);
        assert_eq!(r[1], ["1", "a, \"b\""]);
        assert_eq!(r[2], ["2", "two\nlines"]);
        assert_eq!(r[3], ["3", ""]);
        assert!(parse_csv("").is_empty());
    }

    #[test]
    fn output_splits_into_statements() {
        let stmts: Vec<String> = [
            "insert into t values (1),(2)",
            "select id, note from t",
            "create table u (x int)",
            "update t set id = id returning id",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let out = format!(
            "INSERT 0 2\n{m}1\nid,note\n1,\"x\ny\"\n2,NULL\n{m}2\nCREATE TABLE\n{m}3\nid\n1\n2\nUPDATE 2\n{m}4\n",
            m = MARKER
        );
        let p = parse_output(&out, &stmts);
        assert_eq!(p.len(), 4);
        assert_eq!(p[0].affected, Some(2));
        assert_eq!(p[1].columns, ["id", "note"]);
        assert_eq!(p[1].rows, [["1", "x\ny"], ["2", "NULL"]]);
        assert_eq!(p[2].affected, Some(0));
        assert_eq!(p[3].rows.len(), 2);
        assert_eq!(p[3].affected, Some(2));
    }

    #[test]
    fn connection_checks_and_errors() {
        let ok = PgConn::default();
        assert!(ok.validate().is_ok());
        for bad in [
            PgConn {
                host: "-h".into(),
                ..ok.clone()
            },
            PgConn {
                user: "--x".into(),
                ..ok.clone()
            },
            PgConn {
                database: "".into(),
                ..ok.clone()
            },
            PgConn {
                password_env: "A;rm".into(),
                ..ok.clone()
            },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
        assert!(
            toml::to_string(&PgConn {
                password: Some("secret".into()),
                ..ok.clone()
            })
            .unwrap()
            .find("secret")
            .is_none()
        );
        assert_eq!(
            error_message(
                "psql:<stdin>:3: ERROR:  relation \"x\" does not exist\nLINE 1: ...",
                1
            ),
            "Statement 2: relation \"x\" does not exist"
        );
        assert_eq!(
            select_all("public", "a\"b"),
            "SELECT * FROM \"public\".\"a\"\"b\" LIMIT 100;"
        );
        assert_eq!(
            index_columns("CREATE UNIQUE INDEX u ON public.t USING btree (a, b)"),
            ("a, b".to_string(), true)
        );
    }

    #[test]
    fn schema_from_catalog_rows() {
        let o = |rows: &[&[&str]]| StmtOutput {
            rows: rows
                .iter()
                .map(|r| r.iter().map(|s| s.to_string()).collect())
                .collect(),
            ..Default::default()
        };
        let s = schema_from(&[
            o(&[&["PostgreSQL 16.4 on x86_64-pc-linux-gnu"]]),
            o(&[&["public", "users", "BASE TABLE"], &["public", "v", "VIEW"]]),
            o(&[
                &["public", "users", "id", "integer", "NO", "PRI"],
                &["public", "users", "email", "text", "YES", ""],
            ]),
            o(&[&[
                "public",
                "users",
                "users_pkey",
                "CREATE UNIQUE INDEX users_pkey ON public.users USING btree (id)",
            ]]),
        ]);
        assert_eq!(s.version, "PostgreSQL 16.4");
        assert_eq!(s.tables[0].columns.len(), 2);
        assert!(s.tables[0].columns[0].primary_key);
        assert_eq!(s.tables[0].indexes[0].columns, "id");
        assert!(s.tables[1].view);
    }
}
