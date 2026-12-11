use daedalus_lang::edition::all_languages;
use daedalus_psi_parser::parse;

use super::*;

fn php() -> Language {
    Language::detect(Path::new("x.php"))
}

fn inj(lang: Language, src: &str) -> Vec<Injection> {
    let f = parse(lang, src);
    find_injections(&f, lang)
}

#[test]
fn sql_heuristic_needs_a_keyword_pair() {
    assert!(sql::looks_like_sql("SELECT id FROM users"));
    assert!(sql::looks_like_sql("  insert into t (a) values (1)"));
    assert!(sql::looks_like_sql("UPDATE users SET name = ?"));
    assert!(sql::looks_like_sql("DELETE FROM t WHERE id = 1"));
    assert!(sql::looks_like_sql("CREATE TABLE IF NOT EXISTS t (id int)"));
    assert!(sql::looks_like_sql(
        "WITH x AS (SELECT 1 FROM t) SELECT * FROM x"
    ));
    assert!(!sql::looks_like_sql("Update the user, please"));
    assert!(!sql::looks_like_sql("select a colour"));
    assert!(!sql::looks_like_sql("Delete this file?"));
    assert!(!sql::looks_like_sql("hello SELECT x FROM y"));
}

#[test]
fn sql_tables() {
    let refs: Vec<String> = sql::table_refs(
        "SELECT * FROM users u JOIN \"orders\" o ON o.uid = u.id WHERE x IN (SELECT y FROM t2)",
    )
    .into_iter()
    .map(|t| t.text)
    .collect();
    assert_eq!(refs, ["users", "orders", "t2"]);
    let created = sql::created_tables(
        "-- CREATE TABLE nope (x int)\nCREATE TABLE IF NOT EXISTS main.users (id int);\ncreate temp table logs(x);",
    );
    let names: Vec<&str> = created.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["users", "logs"]);
}

#[test]
fn offset_map_through_escapes() {
    let host = r#"x = "a\tb\u{e9}c""#;
    let content = TextRange::new(5, host.len() as u32 - 1);
    let mut text = String::new();
    let mut m = OffsetMap::new();
    map::decode(host, content, Escapes::Full, &[], "?", &mut text, &mut m);
    assert_eq!(text, "a\tbéc");
    // `b` is host 8, injected 2.
    assert_eq!(m.to_injected(8), Some(2));
    assert_eq!(m.to_host(2), 8);
    // The tab: injected 1 ← host `\t` at 6..8.
    assert_eq!(m.to_host(1), 6);
    assert_eq!(m.to_injected(7), Some(1));
    // `é` (2 bytes) ← `\u{e9}` (6 bytes); `c` after it.
    assert_eq!(m.to_host(5), 15);
    assert_eq!(m.host_range(TextRange::new(0, 6)), content);
}

#[test]
fn python_rust_js_php_strings() {
    let _g = all_languages();
    // Python: heuristic, f-string holes, a raw string.
    let src = "q = \"SELECT name FROM users WHERE id = 1\"\nmsg = \"Update the user\"\nf = f\"DELETE FROM {table} WHERE id = 2\"\nr = r\"SELECT \\n FROM t\"\n";
    let v = inj(Language::Python, src);
    assert_eq!(v.len(), 3, "{v:?}");
    assert_eq!(v[0].text, "SELECT name FROM users WHERE id = 1");
    assert_eq!(v[0].language, sql_language());
    assert_eq!(v[0].reason, InjectionReason::Heuristic);
    assert_eq!(v[1].text, "DELETE FROM ? WHERE id = 2");
    assert_eq!(v[2].text, "SELECT \\n FROM t", "raw: no decoding");
    // Host offset of `users` in the first string.
    let at = v[0].text.find("users").unwrap() as u32;
    assert_eq!(v[0].map.to_host(at) as usize, src.find("users").unwrap());

    // Rust: escapes decoded, offsets mapped back.
    let src = "fn f() { let q = \"SELECT *\\n FROM t\"; }\n";
    let v = inj(Language::Rust, src);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].text, "SELECT *\n FROM t");
    let t = v[0].text.find('t').unwrap() as u32;
    assert_eq!(v[0].map.to_host(t) as usize, src.rfind('t').unwrap());

    // JS template with a substitution; TS the same.
    for lang in [Language::JavaScript, Language::TypeScript] {
        let src = "const q = `SELECT * FROM users WHERE id = ${id}`;\n";
        let v = inj(lang, src);
        assert_eq!(v.len(), 1, "{lang:?}");
        assert_eq!(v[0].text, "SELECT * FROM users WHERE id = ?");
    }

    // PHP: double-quoted with a variable hole; single-quoted.
    let src = "<?php\n$a = \"SELECT * FROM users WHERE id = $id\";\n$b = 'INSERT INTO logs (m) VALUES (\\'x\\')';\n";
    let v: Vec<Injection> = inj(php(), src)
        .into_iter()
        .filter(Injection::in_string)
        .collect();
    assert_eq!(v.len(), 2, "{v:?}");
    assert_eq!(v[0].text, "SELECT * FROM users WHERE id = ?");
    assert_eq!(v[1].text, "INSERT INTO logs (m) VALUES ('x')");
}

#[test]
fn language_markers() {
    let _g = all_languages();
    let src = "// language=SQL\nconst q = \"select 1\";\nconst h = \"select 2\";\n";
    let v = inj(Language::JavaScript, src);
    assert_eq!(v.len(), 1, "only the marked one");
    assert_eq!(v[0].reason, InjectionReason::Marker);
    assert_eq!(v[0].text, "select 1");
    let src = "# language=html\npage = \"<b>hi</b>\"\n";
    let v = inj(Language::Python, src);
    assert_eq!(v[0].language, Language::Html);
    assert_eq!(marker_language("/* language=css */"), Some(Language::Css));
    assert_eq!(marker_language("// language=cobol"), None);
}

#[test]
fn html_vue_svelte_and_php_blocks() {
    let _g = all_languages();
    let src = "<html><style>a { color: red }</style><script>let x = 1;</script>\n<script type=\"text/template\"><b></b></script></html>\n";
    let v = inj(Language::Html, src);
    let langs: Vec<Language> = v.iter().map(|i| i.language).collect();
    assert_eq!(langs, [Language::Css, Language::JavaScript]);
    assert_eq!(v[1].text, "let x = 1;");
    assert_eq!(
        v[1].map.to_host(4) as usize,
        src.find("x = 1").unwrap(),
        "verbatim map"
    );
    let vue = "<template><p>{{ a }}</p></template>\n<script lang=\"ts\">\nconst a: number = 1\n</script>\n";
    let v = inj(Language::Vue, vue);
    assert_eq!(v.len(), 1);
    assert_eq!(v[0].language, Language::TypeScript);
    let svelte = "<script>let n = 0;</script>\n<button>{n}</button>\n";
    assert_eq!(
        inj(Language::Svelte, svelte)[0].language,
        Language::JavaScript
    );

    let src = "<h1>Hi</h1>\n<?php echo 1; ?>\n<p>Bye</p>\n";
    let v = inj(php(), src);
    let html: Vec<&Injection> = v.iter().filter(|i| !i.in_string()).collect();
    assert_eq!(html.len(), 1);
    assert_eq!(html[0].language, Language::Html);
    assert!(html[0].text.contains("<h1>Hi</h1>") && html[0].text.contains("<p>Bye</p>"));
    // A nested PSI of the HTML.
    let nested = parse_injection(html[0].clone());
    assert!(nested.file.elements().count() > 3);
}

#[test]
fn injected_sql_gets_colours_on_the_host() {
    let _g = all_languages();
    let src = "q = \"SELECT name FROM users\"\n";
    let v = inj(Language::Python, src);
    let hl = highlights(&v[0]);
    let select = src.find("SELECT").unwrap() as u32;
    assert!(
        hl.iter()
            .any(|(r, h)| *h == Highlight::Keyword && r.start == select && r.len() == 6),
        "{hl:?}"
    );
    let nested = parse_injection(v[0].clone());
    assert_eq!(nested.file.text(), "SELECT name FROM users");
}
