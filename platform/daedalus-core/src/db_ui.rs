//! State behind the Database tool window (and the Daedalus DB edition's
//! client): the connections (SQLite files, MySQL / MariaDB, PostgreSQL),
//! the open one's schema tree, the query console, the result grid with
//! sorting, and the session's query history. Queries run on a background
//! thread in the app layer.
//!
//! Passwords are never written to the settings file: they are typed for
//! the session (MySQL, PostgreSQL), read from the project's `.env`
//! (MySQL), or read from an environment variable the connection names
//! (PostgreSQL), or from `~/.pgpass` / `~/.my.cnf` by the clients.

use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::command::{Command, DbAction};
use crate::database::{DbTarget, QueryResult, Schema};
use crate::mysql::MySqlConn;
use crate::postgres::PgConn;
use crate::state::AppState;

/// Queries the history keeps (newest last).
pub const HISTORY_LEN: usize = 200;

/// One query run in this session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    pub sql: String,
    /// The connection's label.
    pub target: String,
    /// Rows shown or changed, or the error.
    pub outcome: Result<String, String>,
    pub elapsed_ms: u128,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DatabaseState {
    /// SQLite files (found in the project or added), the `.env`
    /// connection and the saved MySQL and PostgreSQL connections.
    pub targets: Vec<DbTarget>,
    pub current: Option<DbTarget>,
    pub schema: Option<Result<Schema, String>>,
    /// Tree nodes shown open: `Table::key()`s and `schema:<name>`.
    pub expanded: BTreeSet<String>,
    pub sql: String,
    pub result: Option<Result<QueryResult, String>>,
    pub running: bool,
    /// The SQL being run (for the history).
    pub running_sql: String,
    /// Result grid sort: column and descending.
    pub sort: Option<(usize, bool)>,
    pub history: Vec<HistoryEntry>,
    pub show_history: bool,
    /// New MySQL connection form, when open.
    pub mysql_form: Option<MySqlConn>,
    /// New PostgreSQL connection form, when open.
    pub pg_form: Option<PgConn>,
    /// Open SQLite file form (a path), when open.
    pub sqlite_form: Option<String>,
}

/// Where a typed session password belongs.
fn carry_password(targets: &mut [DbTarget], cur: &DbTarget) {
    for t in targets {
        match (t, cur) {
            (DbTarget::MySql(c), DbTarget::MySql(k)) if c.same_place(k) && c.password.is_none() => {
                c.password = k.password.clone();
            }
            (DbTarget::Postgres(c), DbTarget::Postgres(k))
                if c.same_place(k) && c.password.is_none() =>
            {
                c.password = k.password.clone();
            }
            _ => {}
        }
    }
}

impl AppState {
    /// Find the databases and open the current one (or the first).
    pub(crate) fn refresh_databases(&mut self) {
        let root = self.project.root.clone();
        self.db.targets = crate::database::targets(root.as_deref(), &self.config.database);
        // Keep a typed password across refreshes.
        if let Some(cur) = self.db.current.clone() {
            carry_password(&mut self.db.targets, &cur);
        }
        let keep = self
            .db
            .current
            .as_ref()
            .and_then(|c| self.db.targets.iter().find(|t| same_target(t, c)).cloned());
        match keep.or_else(|| self.db.targets.first().cloned()) {
            Some(t) => self.select_database(t),
            None => {
                self.db.current = None;
                self.db.schema = None;
            }
        }
    }

    fn select_database(&mut self, target: DbTarget) {
        if !self
            .db
            .current
            .as_ref()
            .is_some_and(|c| same_target(c, &target))
        {
            self.db.result = None;
            self.db.sort = None;
            self.db.expanded.clear();
            self.db.sql.clear();
        }
        self.db.schema = None;
        self.db.current = Some(target.clone());
        self.effects.push(Command::DbLoad(target));
    }

    pub(crate) fn db_action(&mut self, action: DbAction) {
        match action {
            DbAction::Select(t) => self.select_database(t),
            DbAction::Refresh => self.refresh_databases(),
            DbAction::ToggleTable(t) => {
                if !self.db.expanded.remove(&t) {
                    self.db.expanded.insert(t);
                }
            }
            DbAction::SetSql(s) => self.db.sql = s,
            DbAction::QueryTable { schema, name } => {
                if let Some(cur) = &self.db.current {
                    self.db.sql = cur.select_all(&schema, &name);
                    let sql = self.db.sql.clone();
                    self.run_sql(sql);
                }
            }
            DbAction::Run => {
                let sql = self.db.sql.clone();
                self.run_sql(sql);
            }
            DbAction::RunAt(caret) => match crate::database::statement_at(&self.db.sql, caret) {
                Some(s) => self.run_sql(s),
                None => self.report("No statement at the caret", true),
            },
            DbAction::Sort(col) => {
                let desc = matches!(self.db.sort, Some((c, false)) if c == col);
                self.db.sort = Some((col, desc));
                if let Some(Ok(r)) = &mut self.db.result {
                    crate::database::sort_rows(&mut r.rows, col, desc);
                }
            }
            DbAction::ToggleHistory => self.db.show_history ^= true,
            DbAction::UseHistory(i) => {
                if let Some(h) = self.db.history.get(i) {
                    self.db.sql = h.sql.clone();
                    self.db.show_history = false;
                }
            }
            DbAction::ClearHistory => self.db.history.clear(),
            DbAction::ToggleMySqlForm => {
                self.db.mysql_form = match self.db.mysql_form.take() {
                    Some(_) => None,
                    None => Some(MySqlConn::default()),
                };
                self.db.pg_form = None;
                self.db.sqlite_form = None;
            }
            DbAction::SetMySqlForm(c) => self.db.mysql_form = Some(c),
            DbAction::AddMySql => self.add_mysql(),
            DbAction::RemoveMySql(c) => {
                let before = self.config.database.mysql.len();
                self.config.database.mysql.retain(|s| !s.same_place(&c));
                self.forget(before != self.config.database.mysql.len());
                if matches!(&self.db.current, Some(DbTarget::MySql(cur)) if cur.same_place(&c)) {
                    self.db.current = None;
                }
                self.refresh_databases();
            }
            DbAction::TogglePostgresForm => {
                self.db.pg_form = match self.db.pg_form.take() {
                    Some(_) => None,
                    None => Some(PgConn::default()),
                };
                self.db.mysql_form = None;
                self.db.sqlite_form = None;
            }
            DbAction::SetPostgresForm(c) => self.db.pg_form = Some(c),
            DbAction::AddPostgres => self.add_postgres(),
            DbAction::RemovePostgres(c) => {
                let before = self.config.database.postgres.len();
                self.config.database.postgres.retain(|s| !s.same_place(&c));
                self.forget(before != self.config.database.postgres.len());
                if matches!(&self.db.current, Some(DbTarget::Postgres(cur)) if cur.same_place(&c)) {
                    self.db.current = None;
                }
                self.refresh_databases();
            }
            DbAction::ToggleSqliteForm => {
                self.db.sqlite_form = match self.db.sqlite_form.take() {
                    Some(_) => None,
                    None => Some(String::new()),
                };
                self.db.mysql_form = None;
                self.db.pg_form = None;
            }
            DbAction::SetSqliteForm(p) => self.db.sqlite_form = Some(p),
            DbAction::AddSqlite => self.add_sqlite(),
            DbAction::RemoveSqlite(p) => {
                let before = self.config.database.sqlite.len();
                self.config.database.sqlite.retain(|s| *s != p);
                self.forget(before != self.config.database.sqlite.len());
                if self.db.current == Some(DbTarget::Sqlite(p)) {
                    self.db.current = None;
                }
                self.refresh_databases();
            }
            DbAction::SetPassword(pw) => {
                let pw = (!pw.is_empty()).then_some(pw);
                match &mut self.db.current {
                    Some(DbTarget::MySql(c)) => c.password = pw,
                    Some(DbTarget::Postgres(c)) => c.password = pw,
                    _ => return,
                }
                if let Some(cur) = self.db.current.clone() {
                    carry_password(&mut self.db.targets, &cur);
                    self.select_database(cur);
                }
            }
        }
    }

    fn forget(&mut self, changed: bool) {
        if changed {
            self.effects.push(Command::SaveConfig);
        }
    }

    fn add_mysql(&mut self) {
        let Some(mut c) = self.db.mysql_form.clone() else {
            return;
        };
        c.host = c.host.trim().to_owned();
        c.user = c.user.trim().to_owned();
        c.database = c.database.trim().to_owned();
        c.from_env = false;
        if let Err(e) = c.validate() {
            self.report(&e, true);
            return;
        }
        if !self.config.database.mysql.iter().any(|s| s.same_place(&c)) {
            let mut saved = c.clone();
            saved.password = None;
            self.config.database.mysql.push(saved);
            self.effects.push(Command::SaveConfig);
        }
        self.db.mysql_form = None;
        self.db.current = Some(DbTarget::MySql(c));
        self.refresh_databases();
    }

    fn add_postgres(&mut self) {
        let Some(mut c) = self.db.pg_form.clone() else {
            return;
        };
        c.host = c.host.trim().to_owned();
        c.user = c.user.trim().to_owned();
        c.database = c.database.trim().to_owned();
        c.password_env = c.password_env.trim().to_owned();
        if let Err(e) = c.validate() {
            self.report(&e, true);
            return;
        }
        if !self
            .config
            .database
            .postgres
            .iter()
            .any(|s| s.same_place(&c))
        {
            let mut saved = c.clone();
            saved.password = None;
            self.config.database.postgres.push(saved);
            self.effects.push(Command::SaveConfig);
        }
        self.db.pg_form = None;
        self.db.current = Some(DbTarget::Postgres(c));
        self.refresh_databases();
    }

    fn add_sqlite(&mut self) {
        let Some(typed) = self.db.sqlite_form.clone() else {
            return;
        };
        let mut p = PathBuf::from(typed.trim());
        if p.is_relative()
            && let Some(r) = &self.project.root
        {
            p = r.join(p);
        }
        if !crate::database::is_sqlite(&p) {
            self.report(format!("{} is not a SQLite database", p.display()), true);
            return;
        }
        if !self.config.database.sqlite.contains(&p) {
            self.config.database.sqlite.push(p.clone());
            self.effects.push(Command::SaveConfig);
        }
        self.db.sqlite_form = None;
        self.db.current = Some(DbTarget::Sqlite(p));
        self.refresh_databases();
    }

    fn run_sql(&mut self, sql: String) {
        let Some(target) = self.db.current.clone() else {
            self.report(
                "No database: add a .sqlite file or a MySQL / PostgreSQL connection",
                true,
            );
            return;
        };
        if self.db.running || sql.trim().is_empty() {
            return;
        }
        self.db.running = true;
        self.db.running_sql = sql.clone();
        self.effects.push(Command::DbRun { target, sql });
    }

    pub(crate) fn db_loaded(&mut self, target: DbTarget, schema: Result<Schema, String>) {
        if self.db.current.as_ref() == Some(&target) {
            if self.db.sql.is_empty()
                && let Ok(s) = &schema
                && let Some(t) = s.tables.iter().find(|t| !t.view)
            {
                self.db.sql = target.select_all(&t.schema, &t.name);
            }
            // Open the first schema of a PostgreSQL database.
            if let Ok(s) = &schema
                && let Some(t) = s.tables.first()
                && !t.schema.is_empty()
                && !self.db.expanded.iter().any(|k| k.starts_with("schema:"))
            {
                self.db.expanded.insert(format!("schema:{}", t.schema));
            }
            self.db.schema = Some(schema);
        }
    }

    pub(crate) fn db_ran(&mut self, target: DbTarget, result: Result<QueryResult, String>) {
        self.db.running = false;
        let outcome = match &result {
            Ok(r) if r.columns.is_empty() => Ok(format!("{} changed", r.affected.unwrap_or(0))),
            Ok(r) => Ok(format!(
                "{}{} rows",
                r.rows.len(),
                if r.truncated { "+" } else { "" }
            )),
            Err(e) => Err(e.clone()),
        };
        let elapsed_ms = result.as_ref().map(|r| r.elapsed_ms).unwrap_or(0);
        let root = self.project.root.clone().unwrap_or_default();
        self.db.history.push(HistoryEntry {
            sql: std::mem::take(&mut self.db.running_sql),
            target: target.label(&root),
            outcome,
            elapsed_ms,
        });
        if self.db.history.len() > HISTORY_LEN {
            self.db.history.remove(0);
        }
        if self.db.current.as_ref() != Some(&target) {
            return;
        }
        // Writes may change tables and counts.
        let wrote = result.as_ref().is_ok_and(|r| r.affected.is_some());
        self.db.sort = None;
        self.db.result = Some(result);
        if wrote {
            self.effects.push(Command::DbLoad(target));
        }
    }
}

/// The same database, whatever password a connection carries.
fn same_target(a: &DbTarget, b: &DbTarget) -> bool {
    match (a, b) {
        (DbTarget::MySql(x), DbTarget::MySql(y)) => x.same_place(y),
        (DbTarget::Postgres(x), DbTarget::Postgres(y)) => x.same_place(y),
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn table_names_are_quoted_per_engine() {
        let sqlite = DbTarget::Sqlite(PathBuf::from("/x.db"));
        assert_eq!(
            sqlite.select_all("", "x\"; DROP TABLE t; --"),
            "SELECT * FROM \"x\"\"; DROP TABLE t; --\" LIMIT 100;"
        );
        let my = DbTarget::MySql(MySqlConn::default());
        assert_eq!(my.select_all("", "a`b"), "SELECT * FROM `a``b` LIMIT 100;");
        let pg = DbTarget::Postgres(PgConn::default());
        assert_eq!(
            pg.select_all("sales", "orders"),
            "SELECT * FROM \"sales\".\"orders\" LIMIT 100;"
        );
    }

    #[test]
    fn added_mysql_is_saved_without_its_password() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        s.apply(Command::Db(DbAction::ToggleMySqlForm));
        let conn = MySqlConn {
            database: "shop".into(),
            password: Some("secret".into()),
            ..Default::default()
        };
        s.apply(Command::Db(DbAction::SetMySqlForm(conn.clone())));
        let fx = s.apply(Command::Db(DbAction::AddMySql));
        assert!(fx.contains(&Command::SaveConfig));
        assert_eq!(s.config.database.mysql.len(), 1);
        assert_eq!(s.config.database.mysql[0].password, None);
        assert!(toml::to_string(&s.config).unwrap().find("secret").is_none());
        // The session keeps the typed password for the open connection.
        assert!(
            matches!(&s.db.current, Some(DbTarget::MySql(c)) if c.password.as_deref() == Some("secret"))
        );
        assert!(
            fx.iter()
                .any(|f| matches!(f, Command::DbLoad(DbTarget::MySql(_))))
        );
        // Option-like hosts are refused.
        s.apply(Command::Db(DbAction::ToggleMySqlForm));
        s.apply(Command::Db(DbAction::SetMySqlForm(MySqlConn {
            host: "--init-command=x".into(),
            ..Default::default()
        })));
        s.apply(Command::Db(DbAction::AddMySql));
        assert_eq!(s.config.database.mysql.len(), 1);
        s.apply(Command::Db(DbAction::RemoveMySql(conn)));
        assert!(s.config.database.mysql.is_empty());
    }

    #[test]
    fn postgres_password_stays_in_the_session() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        s.apply(Command::Db(DbAction::TogglePostgresForm));
        let conn = PgConn {
            database: "shop".into(),
            password: Some("hunter2".into()),
            password_env: "SHOP_PG".into(),
            ..Default::default()
        };
        s.apply(Command::Db(DbAction::SetPostgresForm(conn.clone())));
        s.apply(Command::Db(DbAction::AddPostgres));
        assert_eq!(s.config.database.postgres.len(), 1);
        let toml = toml::to_string(&s.config).unwrap();
        assert!(!toml.contains("hunter2") && toml.contains("SHOP_PG"));
        // A refresh keeps the typed password on the open connection.
        s.apply(Command::Db(DbAction::Refresh));
        assert!(
            matches!(&s.db.current, Some(DbTarget::Postgres(c)) if c.password.as_deref() == Some("hunter2"))
        );
        s.apply(Command::Db(DbAction::SetPassword("new".into())));
        assert!(
            matches!(&s.db.current, Some(DbTarget::Postgres(c)) if c.password.as_deref() == Some("new"))
        );
        s.apply(Command::Db(DbAction::RemovePostgres(conn)));
        assert!(s.config.database.postgres.is_empty());
    }

    #[test]
    fn console_runs_the_statement_at_the_caret_and_keeps_history() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        let target = DbTarget::Sqlite(PathBuf::from("/tmp/x.db"));
        s.db.current = Some(target.clone());
        s.apply(Command::Db(DbAction::SetSql("select 1;\nselect 2;".into())));
        let fx = s.apply(Command::Db(DbAction::RunAt(12)));
        assert!(
            fx.iter()
                .any(|c| matches!(c, Command::DbRun { sql, .. } if sql == "select 2"))
        );
        // Busy: a second run waits.
        assert!(s.apply(Command::Db(DbAction::Run)).is_empty());
        let result = QueryResult {
            columns: vec!["n".into()],
            rows: vec![vec!["2".into()], vec!["10".into()], vec!["1".into()]],
            ..Default::default()
        };
        s.apply(Command::DbRan {
            target: target.clone(),
            result: Box::new(Ok(result)),
        });
        assert_eq!(s.db.history.len(), 1);
        assert_eq!(s.db.history[0].sql, "select 2");
        assert_eq!(s.db.history[0].outcome, Ok("3 rows".into()));
        s.apply(Command::Db(DbAction::Sort(0)));
        let col = |s: &AppState| match &s.db.result {
            Some(Ok(r)) => r.rows.iter().map(|r| r[0].clone()).collect::<Vec<_>>(),
            _ => vec![],
        };
        assert_eq!(col(&s), ["1", "2", "10"]);
        s.apply(Command::Db(DbAction::Sort(0)));
        assert_eq!(col(&s), ["10", "2", "1"]);
        s.apply(Command::Db(DbAction::SetSql(String::new())));
        s.apply(Command::Db(DbAction::UseHistory(0)));
        assert_eq!(s.db.sql, "select 2");
        // A file that is not SQLite is refused.
        s.apply(Command::Db(DbAction::ToggleSqliteForm));
        s.apply(Command::Db(DbAction::SetSqliteForm(
            "/nonexistent.db".into(),
        )));
        s.apply(Command::Db(DbAction::AddSqlite));
        assert!(s.config.database.sqlite.is_empty() && s.status.error);
    }
}
