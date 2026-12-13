//! The tutorial library: tutorials made of chapters, each chapter a Markdown
//! page with runnable examples and quizzes.
//!
//! A tutorial is a folder `tutorials/<id>/` with `tutorial.toml` (title,
//! language, category, the ordered chapter list) and `chapters/<chapter>.md`.
//! A chapter page is ordinary Markdown ([`crate::markdown`]) plus:
//!
//! - ```` ```python run ```` : an example with a **Try it** button;
//! - ```` ```output ```` right after it: what the example prints (the
//!   tests run every example that has one and compare);
//! - `![alt](images/x.svg)` on its own line: a figure, an SVG from the
//!   tutorial's `images/` folder ([`asset`]);
//! - ```` ```quiz ````: questions, each `? prompt`, then options (`- wrong`,
//!   `* right`, exactly one right) and an optional `> explanation`, with a
//!   blank line between questions.

use serde::Deserialize;

use crate::markdown::{self, Block};

mod builtin {
    include!(concat!(env!("OUT_DIR"), "/builtin_tutorials.rs"));
}

/// One tutorial's `tutorial.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tutorial {
    pub id: String,
    pub title: String,
    /// The language its examples are written in by default (`python`, …).
    pub language: String,
    /// Shelf on the library home: one of [`CATEGORIES`].
    pub category: String,
    pub summary: String,
    /// Beginner, Intermediate, Advanced.
    pub level: String,
    #[serde(rename = "chapter")]
    pub chapters: Vec<ChapterMeta>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterMeta {
    pub id: String,
    pub title: String,
    /// Sidebar group; consecutive chapters with the same section share one.
    pub section: String,
}

impl Tutorial {
    pub fn chapter_index(&self, id: &str) -> Option<usize> {
        self.chapters.iter().position(|c| c.id == id)
    }
}

/// The shelves of the library home, in order.
pub const CATEGORIES: &[&str] = &[
    "Programming",
    "Web",
    "Databases",
    "Computer Science",
    "Tools",
];

/// Every built-in tutorial, in shelf order (only the `tutorial.toml` files
/// are parsed; chapters are read when opened).
pub fn catalog() -> Result<Vec<Tutorial>, String> {
    let mut out = Vec::new();
    for (folder, rel, bytes) in builtin::FILES {
        if *rel != "tutorial.toml" {
            continue;
        }
        let text = std::str::from_utf8(bytes).map_err(|e| format!("{folder}: {e}"))?;
        let t: Tutorial = toml::from_str(text).map_err(|e| format!("{folder}: {e}"))?;
        if t.id != *folder {
            return Err(format!("{folder}: id is {}", t.id));
        }
        out.push(t);
    }
    out.sort_by_key(|t| {
        (
            CATEGORIES
                .iter()
                .position(|c| *c == t.category)
                .unwrap_or(CATEGORIES.len()),
            ORDER
                .iter()
                .position(|id| *id == t.id)
                .unwrap_or(ORDER.len()),
        )
    });
    Ok(out)
}

/// Order of the tutorials on their shelf.
const ORDER: &[&str] = &[
    "python",
    "rust",
    "c",
    "cpp",
    "java",
    "go",
    "csharp",
    "kotlin",
    "php",
    "html",
    "css",
    "javascript",
    "typescript",
    "sql",
    "dsa",
    "regex",
    "bash",
    "git",
];

/// A chapter's Markdown source.
pub fn chapter_source(tutorial: &str, chapter: &str) -> Option<&'static str> {
    let rel = format!("chapters/{chapter}.md");
    builtin::FILES
        .iter()
        .find(|(f, r, _)| *f == tutorial && *r == rel)
        .and_then(|(_, _, b)| std::str::from_utf8(b).ok())
}

/// Another file of a tutorial (a figure), by its path in the tutorial
/// folder (`images/stack.svg`).
pub fn asset(tutorial: &str, rel: &str) -> Option<&'static [u8]> {
    builtin::FILES
        .iter()
        .find(|(f, r, _)| *f == tutorial && *r == rel)
        .map(|(_, _, b)| *b)
}

/// A runnable example.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Example {
    /// `python`, `rust`, `sql`, `html`, …
    pub lang: String,
    pub code: String,
    /// What it prints, if the page shows it.
    pub output: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub prompt: String,
    pub options: Vec<String>,
    /// Index of the right option.
    pub answer: usize,
    pub explain: String,
}

/// A piece of a chapter page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(Block),
    /// Examples are numbered in page order (the Try-it index).
    Example(usize, Example),
    /// Questions are numbered across the page.
    Quiz(Vec<(usize, Question)>),
}

/// Parse a chapter page.
pub fn parse_chapter(src: &str) -> Result<Vec<Piece>, String> {
    let mut out = Vec::new();
    let (mut examples, mut questions) = (0, 0);
    let mut blocks = markdown::parse(src).into_iter().peekable();
    while let Some(b) = blocks.next() {
        match b {
            Block::Code { lang, text } => {
                let mut words = lang.split_whitespace();
                let first = words.next().unwrap_or("").to_ascii_lowercase();
                let run = words.any(|w| w == "run");
                if first == "quiz" {
                    let qs = parse_quiz(&text)?;
                    let numbered = qs
                        .into_iter()
                        .map(|q| {
                            questions += 1;
                            (questions - 1, q)
                        })
                        .collect();
                    out.push(Piece::Quiz(numbered));
                } else if run {
                    let output = match blocks.peek() {
                        Some(Block::Code { lang, text }) if lang.trim() == "output" => {
                            let t = text.clone();
                            blocks.next();
                            Some(t)
                        }
                        _ => None,
                    };
                    out.push(Piece::Example(
                        examples,
                        Example {
                            lang: first,
                            code: text,
                            output,
                        },
                    ));
                    examples += 1;
                } else {
                    out.push(Piece::Text(Block::Code { lang, text }));
                }
            }
            b => out.push(Piece::Text(b)),
        }
    }
    Ok(out)
}

fn parse_quiz(text: &str) -> Result<Vec<Question>, String> {
    let mut out = Vec::new();
    for chunk in text.split("\n\n").map(str::trim).filter(|c| !c.is_empty()) {
        let mut q = Question {
            prompt: String::new(),
            options: Vec::new(),
            answer: usize::MAX,
            explain: String::new(),
        };
        for line in chunk.lines().map(str::trim) {
            if let Some(p) = line.strip_prefix("? ") {
                q.prompt = p.to_owned();
            } else if let Some(o) = line.strip_prefix("* ") {
                if q.answer != usize::MAX {
                    return Err(format!("quiz {:?}: two right answers", q.prompt));
                }
                q.answer = q.options.len();
                q.options.push(o.to_owned());
            } else if let Some(o) = line.strip_prefix("- ") {
                q.options.push(o.to_owned());
            } else if let Some(x) = line.strip_prefix("> ") {
                if !q.explain.is_empty() {
                    q.explain.push(' ');
                }
                q.explain.push_str(x);
            } else {
                return Err(format!("quiz: cannot read {line:?}"));
            }
        }
        if q.prompt.is_empty() || q.options.len() < 2 || q.answer == usize::MAX {
            return Err(format!(
                "quiz {:?}: needs a `? prompt`, two options and one `*` answer",
                q.prompt
            ));
        }
        out.push(q);
    }
    Ok(out)
}

/// How an example runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Runner {
    /// Write `file` and run each step in turn (`{file}`: the file name,
    /// `{exe}`: the program a compile step makes).
    Process {
        file: &'static str,
        steps: Vec<Vec<String>>,
    },
    /// In-process SQLite: [`run_sql`].
    Sql,
    /// A page shown in the browser.
    Page,
}

/// The runner for an example language, if it has one.
pub fn runner(lang: &str) -> Option<Runner> {
    let steps = |s: &[&[&str]]| {
        s.iter()
            .map(|a| a.iter().map(|w| (*w).to_owned()).collect())
            .collect()
    };
    let cc = if cfg!(windows) { "gcc" } else { "cc" };
    let python = if cfg!(windows) { "python" } else { "python3" };
    Some(match lang {
        "python" | "py" => Runner::Process {
            file: "main.py",
            steps: steps(&[&[python, "{file}"]]),
        },
        "javascript" | "js" => Runner::Process {
            file: "main.js",
            steps: steps(&[&["node", "{file}"]]),
        },
        "go" => Runner::Process {
            file: "main.go",
            steps: steps(&[&["go", "run", "{file}"]]),
        },
        // Single-file source launch: no separate javac step.
        "java" => Runner::Process {
            file: "Main.java",
            steps: steps(&[&["java", "{file}"]]),
        },
        "rust" | "rs" => Runner::Process {
            file: "main.rs",
            steps: steps(&[
                &["rustc", "--edition", "2021", "{file}", "-o", "{exe}"],
                &["{exe}"],
            ]),
        },
        "c" => Runner::Process {
            file: "main.c",
            steps: steps(&[
                &[cc, "-std=c11", "-Wall", "{file}", "-o", "{exe}", "-lm"],
                &["{exe}"],
            ]),
        },
        "cpp" | "c++" => Runner::Process {
            file: "main.cpp",
            steps: steps(&[
                &["c++", "-std=c++20", "-Wall", "{file}", "-o", "{exe}"],
                &["{exe}"],
            ]),
        },
        // .NET 10+: `dotnet run file.cs` runs one file.
        "csharp" | "cs" => Runner::Process {
            file: "Program.cs",
            steps: steps(&[&["dotnet", "run", "{file}"]]),
        },
        "kotlin" | "kt" => Runner::Process {
            file: "main.kt",
            steps: steps(&[
                &["kotlinc", "{file}", "-include-runtime", "-d", "main.jar"],
                &["java", "-jar", "main.jar"],
            ]),
        },
        "php" => Runner::Process {
            file: "main.php",
            steps: steps(&[&["php", "{file}"]]),
        },
        // Node 23.6+ strips the type annotations itself.
        "typescript" | "ts" => Runner::Process {
            file: "main.ts",
            steps: steps(&[&["node", "{file}"]]),
        },
        "bash" | "sh" => Runner::Process {
            file: "main.sh",
            steps: steps(&[&["bash", "{file}"]]),
        },
        "sql" => Runner::Sql,
        "html" | "css" => Runner::Page,
        _ => return None,
    })
}

/// The file Try it writes for a page example: a snippet is wrapped in a
/// small UTF-8 document with a readable default style; a full document
/// (it has `<html`) is kept as written.
pub fn page_document(code: &str) -> String {
    if code.to_ascii_lowercase().contains("<html") {
        return code.to_owned();
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <title>Daedalus Academy example</title>\n\
         <style>body {{ font-family: system-ui, sans-serif; margin: 2rem; line-height: 1.5; }}</style>\n\
         </head>\n<body>\n{code}\n</body>\n</html>\n"
    )
}

/// The program name a compile step writes (`main`, `main.exe` on Windows).
pub fn exe_name() -> &'static str {
    if cfg!(windows) { "main.exe" } else { "main" }
}

/// Run SQL statements on a fresh in-memory database; every statement that
/// returns rows prints them as a table, as the `sqlite3` shell does with
/// `.mode box` (simplified).
pub fn run_sql(sql: &str) -> Result<String, String> {
    let db = rusqlite::Connection::open_in_memory().map_err(|e| e.to_string())?;
    let mut out = String::new();
    use rusqlite::fallible_iterator::FallibleIterator as _;
    let mut batch = rusqlite::Batch::new(&db, sql);
    while let Some(mut stmt) = batch.next().map_err(|e| e.to_string())? {
        let n = stmt.column_count();
        if n == 0 {
            stmt.raw_execute().map_err(|e| e.to_string())?;
            continue;
        }
        let names: Vec<String> = stmt.column_names().map(str::to_owned).collect();
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut q = stmt.raw_query();
        while let Some(r) = q.next().map_err(|e| e.to_string())? {
            let mut row = Vec::with_capacity(n);
            for i in 0..n {
                use rusqlite::types::ValueRef;
                row.push(match r.get_ref(i).map_err(|e| e.to_string())? {
                    ValueRef::Null => "NULL".to_owned(),
                    ValueRef::Integer(v) => v.to_string(),
                    ValueRef::Real(v) => v.to_string(),
                    ValueRef::Text(t) => String::from_utf8_lossy(t).into_owned(),
                    ValueRef::Blob(b) => format!("<{} bytes>", b.len()),
                });
            }
            rows.push(row);
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&table(&names, &rows));
    }
    Ok(out)
}

fn table(names: &[String], rows: &[Vec<String>]) -> String {
    let width = |i: usize| {
        rows.iter()
            .map(|r| r[i].chars().count())
            .chain([names[i].chars().count()])
            .max()
            .unwrap_or(0)
    };
    let widths: Vec<usize> = (0..names.len()).map(width).collect();
    let line = |cells: &[String]| {
        let mut s = String::new();
        for (i, c) in cells.iter().enumerate() {
            if i > 0 {
                s.push_str(" | ");
            }
            s.push_str(c);
            if i + 1 < cells.len() {
                s.push_str(&" ".repeat(widths[i] - c.chars().count()));
            }
        }
        s.trim_end().to_owned()
    };
    let mut out = line(names);
    out.push('\n');
    let rule: Vec<String> = widths.iter().map(|w| "-".repeat(*w)).collect();
    out.push_str(&rule.join("-+-"));
    for r in rows {
        out.push('\n');
        out.push_str(&line(r));
    }
    if rows.is_empty() {
        out.push_str("\n(no rows)");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapter_pieces() {
        let src = "# T\n\nText.\n\n```python run\nprint(1)\n```\n\n```output\n1\n```\n\n```rust\nfn f() {}\n```\n\n```quiz\n? Two?\n- 1\n* 2\n> Because.\n\n? Three?\n* 3\n- 4\n```\n";
        let pieces = parse_chapter(src).unwrap();
        assert!(
            matches!(&pieces[2], Piece::Example(0, e) if e.output.as_deref() == Some("1") && e.lang == "python")
        );
        assert!(matches!(&pieces[3], Piece::Text(Block::Code { .. })));
        let Piece::Quiz(qs) = &pieces[4] else {
            panic!()
        };
        assert_eq!(qs[0].1.answer, 1);
        assert_eq!(qs[0].1.explain, "Because.");
        assert_eq!(qs[1].0, 1);
        assert!(parse_chapter("```quiz\n? x\n* a\n* b\n```").is_err());
        assert!(parse_chapter("```quiz\n? x\n- a\n- b\n```").is_err());
    }

    #[test]
    fn pages() {
        let doc = page_document("<p>hi</p>");
        assert!(
            doc.starts_with("<!DOCTYPE html>")
                && doc.contains("<p>hi</p>")
                && doc.contains("utf-8")
        );
        let full = "<!DOCTYPE html>\n<html><body>x</body></html>";
        assert_eq!(page_document(full), full);
    }

    #[test]
    fn sql_tables() {
        let out = run_sql(
            "CREATE TABLE t (name TEXT, n INTEGER);
             INSERT INTO t VALUES ('ann', 3), ('bo', NULL);
             SELECT * FROM t ORDER BY name;",
        )
        .unwrap();
        assert_eq!(out, "name | n\n-----+-----\nann  | 3\nbo   | NULL");
        assert!(run_sql("SELEC 1").is_err());
    }
}
