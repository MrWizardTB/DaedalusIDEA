//! Standard-library and builtin names per language, compiled in from
//! `stdlib/<key>.txt`, for Daedalus LS completion, hover and parameter
//! info. No toolchain is needed: the tables are data.
//!
//! File format: one entry per line, tab-separated `kind`, `name`,
//! `signature`, `doc` (the last two may be empty). Kinds: `kw` keyword,
//! `fn` function, `type`, `const`, `mod` module, `snip` snippet (the
//! signature column is the LSP snippet body; `\n` and `\t` are escapes).
//! Lines starting with `#` are comments.

use std::sync::OnceLock;

use crate::language::Language;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltinKind {
    Keyword,
    Function,
    Type,
    Constant,
    Module,
    Snippet,
}

/// One builtin name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Builtin {
    pub kind: BuiltinKind,
    pub name: &'static str,
    /// `print(value, ...)`; for snippets the body (escapes expanded).
    pub signature: String,
    pub doc: &'static str,
}

/// (key, file) for every table. Keys are `more_languages` ids for
/// server-only languages and lower-case names for built-in ones.
const TABLES: &[(&str, &str)] = &[
    ("c", include_str!("../stdlib/c.txt")),
    ("clojure", include_str!("../stdlib/clojure.txt")),
    ("csharp", include_str!("../stdlib/csharp.txt")),
    ("dart", include_str!("../stdlib/dart.txt")),
    ("elixir", include_str!("../stdlib/elixir.txt")),
    ("fennel", include_str!("../stdlib/fennel.txt")),
    ("go", include_str!("../stdlib/go.txt")),
    ("haskell", include_str!("../stdlib/haskell.txt")),
    ("java", include_str!("../stdlib/java.txt")),
    ("javascript", include_str!("../stdlib/javascript.txt")),
    ("lua", include_str!("../stdlib/lua.txt")),
    ("luau", include_str!("../stdlib/luau.txt")),
    ("ocaml", include_str!("../stdlib/ocaml.txt")),
    ("python", include_str!("../stdlib/python.txt")),
    ("ruby", include_str!("../stdlib/ruby.txt")),
    ("rust", include_str!("../stdlib/rust.txt")),
    ("sql", include_str!("../stdlib/sql.txt")),
    ("swift", include_str!("../stdlib/swift.txt")),
    ("yaml", include_str!("../stdlib/yaml.txt")),
    ("zig", include_str!("../stdlib/zig.txt")),
];

/// The table key of `lang`, if it has one.
fn key(lang: Language) -> Option<&'static str> {
    Some(match lang {
        Language::Python => "python",
        Language::Rust => "rust",
        Language::Go => "go",
        Language::Java | Language::Kotlin => "java",
        Language::C | Language::Cpp => "c",
        Language::JavaScript | Language::TypeScript | Language::Vue | Language::Svelte => {
            "javascript"
        }
        Language::Extra(_) => {
            let id = lang.extra()?.id;
            TABLES.iter().find(|(k, _)| *k == id)?.0
        }
        _ => return None,
    })
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n").replace("\\t", "\t")
}

fn parse(text: &'static str) -> Vec<Builtin> {
    let mut out = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let mut f = line.split('\t');
        let kind = match f.next().unwrap_or("") {
            "kw" => BuiltinKind::Keyword,
            "fn" => BuiltinKind::Function,
            "type" => BuiltinKind::Type,
            "const" => BuiltinKind::Constant,
            "mod" => BuiltinKind::Module,
            "snip" => BuiltinKind::Snippet,
            _ => continue,
        };
        let Some(name) = f.next().filter(|n| !n.is_empty()) else {
            continue;
        };
        let signature = unescape(f.next().unwrap_or(""));
        let doc = f.next().unwrap_or("");
        out.push(Builtin {
            kind,
            name,
            signature,
            doc,
        });
    }
    out
}

/// Every builtin of `lang` (empty when it has no table).
pub fn table(lang: Language) -> &'static [Builtin] {
    static PARSED: [OnceLock<Vec<Builtin>>; TABLES.len()] =
        [const { OnceLock::new() }; TABLES.len()];
    let Some(k) = key(lang) else {
        return &[];
    };
    let Some(i) = TABLES.iter().position(|(t, _)| *t == k) else {
        return &[];
    };
    PARSED[i].get_or_init(|| parse(TABLES[i].1))
}

/// The keywords of `lang`'s table, as static strings.
pub fn keywords(lang: Language) -> &'static [&'static str] {
    static KW: [OnceLock<Vec<&'static str>>; TABLES.len()] =
        [const { OnceLock::new() }; TABLES.len()];
    let Some(k) = key(lang) else {
        return &[];
    };
    let Some(i) = TABLES.iter().position(|(t, _)| *t == k) else {
        return &[];
    };
    KW[i].get_or_init(|| {
        table(lang)
            .iter()
            .filter(|b| b.kind == BuiltinKind::Keyword)
            .map(|b| b.name)
            .collect()
    })
}

/// The non-snippet builtin named `name`.
pub fn find(lang: Language, name: &str) -> Option<&'static Builtin> {
    table(lang)
        .iter()
        .find(|b| b.name == name && b.kind != BuiltinKind::Snippet)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_table_parses_and_has_keywords() {
        for (k, text) in TABLES {
            let t = parse(text);
            assert!(t.len() >= 10, "{k}: only {} entries", t.len());
            for line in text.lines() {
                if line.trim().is_empty() || line.starts_with('#') {
                    continue;
                }
                let kind = line.split('\t').next().unwrap_or("");
                assert!(
                    ["kw", "fn", "type", "const", "mod", "snip"].contains(&kind),
                    "{k}: bad line {line:?}"
                );
            }
            // A table key is a real language.
            let known = ["python", "rust", "go", "java", "c", "javascript"].contains(k)
                || crate::more_languages::EXTRA.iter().any(|e| e.id == *k);
            assert!(known, "{k}");
        }
    }

    #[test]
    fn lookups() {
        let _all = crate::edition::all_languages();
        let zig = Language::every()
            .find(|l| l.extra().is_some_and(|e| e.id == "zig"))
            .unwrap();
        assert!(keywords(zig).contains(&"comptime"));
        assert!(find(zig, "@import").is_some());
        assert!(find(Language::Python, "print").is_some());
        assert!(table(Language::PlainText).is_empty());
    }
}
