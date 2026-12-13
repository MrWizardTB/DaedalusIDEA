//! A small SQL scanner: is a string SQL, which tables does it name, which
//! tables does a `.sql` file create. Heuristic (no SQL grammar here).

use daedalus_psi_core::TextRange;

/// One word or quoted identifier of SQL text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    /// Unquoted text (`"users"` → `users`).
    pub text: String,
    /// The whole token, quotes included.
    pub range: TextRange,
    pub quoted: bool,
}

/// Words and quoted identifiers, skipping string literals, comments,
/// numbers and punctuation (`(` is kept as a token, for `AS (`).
pub fn tokens(sql: &str) -> Vec<Token> {
    let b = sql.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if sql[i..].starts_with("--") || c == b'#' {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
        } else if sql[i..].starts_with("/*") {
            i = sql[i + 2..].find("*/").map_or(b.len(), |e| i + 2 + e + 2);
        } else if c == b'\'' {
            i += 1;
            while i < b.len() {
                if b[i] == b'\'' {
                    if b.get(i + 1) == Some(&b'\'') {
                        i += 2;
                        continue;
                    }
                    break;
                }
                i += 1;
            }
            i += 1;
        } else if matches!(c, b'"' | b'`' | b'[') {
            let close = if c == b'[' { b']' } else { c };
            let s = i;
            i += 1;
            while i < b.len() && b[i] != close {
                i += 1;
            }
            let e = (i + 1).min(b.len());
            out.push(Token {
                text: sql[s + 1..i.min(b.len())].to_owned(),
                range: TextRange::from_usize(s..e),
                quoted: true,
            });
            i = e;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let s = i;
            while i < b.len()
                && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'.' | b'$'))
            {
                i += 1;
            }
            out.push(Token {
                text: sql[s..i].to_owned(),
                range: TextRange::from_usize(s..i),
                quoted: false,
            });
        } else if c == b'(' {
            out.push(Token {
                text: "(".into(),
                range: TextRange::from_usize(i..i + 1),
                quoted: false,
            });
            i += 1;
        } else if c.is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.') {
                i += 1;
            }
        } else {
            i += c.len_utf8_hint();
        }
    }
    out
}

trait Utf8Hint {
    fn len_utf8_hint(self) -> usize;
}

impl Utf8Hint for u8 {
    /// Byte length of the UTF-8 character starting with this byte.
    fn len_utf8_hint(self) -> usize {
        match self {
            0xF0..=0xFF => 4,
            0xE0..=0xEF => 3,
            0xC0..=0xDF => 2,
            _ => 1,
        }
    }
}

fn is(t: &Token, kw: &str) -> bool {
    !t.quoted && t.text.eq_ignore_ascii_case(kw)
}

/// Whether `text` reads as an SQL statement: it starts with a statement
/// keyword and has the keyword that goes with it (`SELECT … FROM`,
/// `INSERT INTO`, `UPDATE t SET`, `DELETE FROM`, `CREATE TABLE`, `WITH x
/// AS (`, …), so prose such as "Update the user" is not SQL.
pub fn looks_like_sql(text: &str) -> bool {
    let t = tokens(text.trim_start());
    let Some(first) = t.first() else {
        return false;
    };
    if first.range.start != 0 {
        return false;
    }
    let has = |kw: &str, from: usize| t.iter().skip(from).any(|x| is(x, kw));
    let next = |i: usize, kw: &str| t.get(i).is_some_and(|x| is(x, kw));
    match first.text.to_ascii_uppercase().as_str() {
        "SELECT" => has("FROM", 1),
        "INSERT" | "REPLACE" => next(1, "INTO"),
        "UPDATE" => next(2, "SET"),
        "DELETE" => next(1, "FROM"),
        "CREATE" | "DROP" | "ALTER" => t.iter().skip(1).take(4).any(|x| {
            ["TABLE", "INDEX", "VIEW", "TRIGGER", "SCHEMA", "DATABASE"]
                .iter()
                .any(|k| is(x, k))
        }),
        "WITH" => next(2, "AS") && t.get(3).is_some_and(|x| x.text == "("),
        _ => false,
    }
}

/// `IF NOT EXISTS` / `IF EXISTS` after `TABLE`: the index of the name.
fn skip_if_exists(t: &[Token], mut i: usize) -> usize {
    if t.get(i).is_some_and(|x| is(x, "IF")) {
        i += 1;
        if t.get(i).is_some_and(|x| is(x, "NOT")) {
            i += 1;
        }
        if t.get(i).is_some_and(|x| is(x, "EXISTS")) {
            i += 1;
        }
    }
    i
}

const KEYWORDS: &[&str] = &[
    "SELECT", "FROM", "WHERE", "SET", "VALUES", "AS", "ON", "AND", "OR", "NOT", "IF", "EXISTS",
    "TABLE", "INTO", "JOIN", "LEFT", "RIGHT", "INNER", "OUTER", "GROUP", "ORDER", "BY", "LIMIT",
];

/// Table names the statement uses (after `FROM`, `JOIN`, `INTO`,
/// `UPDATE`, `TABLE`), schema prefixes dropped from the name but kept in
/// the range.
pub fn table_refs(sql: &str) -> Vec<Token> {
    let t = tokens(sql);
    let mut out = Vec::new();
    for (i, x) in t.iter().enumerate() {
        let introduces = ["FROM", "JOIN", "INTO", "UPDATE", "TABLE"]
            .iter()
            .any(|k| is(x, k));
        if !introduces {
            continue;
        }
        let j = skip_if_exists(&t, i + 1);
        if let Some(name) = t.get(j)
            && name.text != "("
            && !KEYWORDS.iter().any(|k| is(name, k))
        {
            out.push(name.clone());
        }
    }
    out
}

/// The tables `CREATE TABLE` statements of `sql` declare: (name without
/// schema, range of the name token).
pub fn created_tables(sql: &str) -> Vec<(String, TextRange)> {
    let t = tokens(sql);
    let mut out = Vec::new();
    for i in 0..t.len() {
        if !is(&t[i], "CREATE") {
            continue;
        }
        // CREATE [TEMP|TEMPORARY|UNLOGGED|OR REPLACE …] TABLE
        let Some(k) = (i + 1..(i + 5).min(t.len())).find(|&k| is(&t[k], "TABLE")) else {
            continue;
        };
        let j = skip_if_exists(&t, k + 1);
        if let Some(name) = t.get(j)
            && name.text != "("
        {
            out.push((unqualified(&name.text).to_owned(), name.range));
        }
    }
    out
}

/// `schema.table` → `table`.
pub fn unqualified(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}
