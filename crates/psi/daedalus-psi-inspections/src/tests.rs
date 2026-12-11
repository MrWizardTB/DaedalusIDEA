use daedalus_lang::edition::all_languages;
use daedalus_psi_parser::parse;

use super::*;

fn problems(lang: Language, src: &str) -> Vec<Problem> {
    let f = parse(lang, src);
    run(&f, src)
}

fn ids(ps: &[Problem], src: &str) -> Vec<(&'static str, String)> {
    ps.iter()
        .map(|p| (p.inspection, src[p.range.as_range()].to_owned()))
        .collect()
}

fn of<'a>(ps: &'a [Problem], id: &str) -> Vec<&'a Problem> {
    ps.iter().filter(|p| p.inspection == id).collect()
}

const RUST: &str = "use a::b;\nuse a::b;\nfn f(p: u32, _q: u32, r: u32) -> u32 {\n    let x = 1;\n    let y = g(2);\n    let used = 4;\n    if p > 0 {\n        return used;\n        foo();\n    }\n    for _i in 0..3 {}\n    {\n        let p = 5;\n        h(p);\n    }\n    p\n}\n";

#[test]
fn rust_file() {
    let _g = all_languages();
    let ps = problems(Language::Rust, RUST);
    let got = ids(&ps, RUST);
    assert!(
        got.contains(&("duplicate-import", "use a::b;".into())),
        "{got:?}"
    );
    assert!(got.contains(&("unused-variable", "x".into())), "{got:?}");
    assert!(got.contains(&("unused-variable", "y".into())), "{got:?}");
    assert!(
        !got.contains(&("unused-variable", "used".into())),
        "{got:?}"
    );
    assert!(got.contains(&("unused-parameter", "r".into())), "{got:?}");
    assert!(
        !got.iter().any(|(_, t)| t == "_q"),
        "underscore names are fine"
    );
    assert!(
        got.contains(&("unreachable-code", "foo();".into())),
        "{got:?}"
    );
    assert!(got.contains(&("empty-block", "{}".into())), "{got:?}");
    assert!(got.contains(&("shadowed-variable", "p".into())), "{got:?}");

    // Fixes: `x = 1` can go, `y = g(2)` keeps its call.
    let x = of(&ps, "unused-variable")
        .into_iter()
        .find(|p| &RUST[p.range.as_range()] == "x")
        .unwrap();
    let fixed = apply_edits(RUST, &x.fixes[0].edits);
    assert!(!fixed.contains("let x = 1;") && fixed.contains("    let y = g(2);\n"));
    let y = of(&ps, "unused-variable")
        .into_iter()
        .find(|p| &RUST[p.range.as_range()] == "y")
        .unwrap();
    assert!(y.fixes.is_empty(), "removing it would drop the call");
    let dup = &of(&ps, "duplicate-import")[0];
    assert_eq!(
        apply_edits(RUST, &dup.fixes[0].edits),
        RUST.replacen("use a::b;\n", "", 1)
    );
    let dead = &of(&ps, "unreachable-code")[0];
    let fixed = apply_edits(RUST, &dead.fixes[0].edits);
    assert!(fixed.contains("        return used;\n    }"), "{fixed}");
    // Caret on `x`: its fix.
    let at = RUST.find("x = 1").unwrap() as u32;
    assert_eq!(fixes_at(&ps, at).len(), 1);
}

#[test]
fn python_file() {
    let _g = all_languages();
    let src = "import os\nimport os\ndef f(p, q):\n    x = 1\n    n = 0\n    n += 1\n    try:\n        g()\n    except Exception:\n        pass\n    db.execute(\"SELECT * FROM t WHERE id = \" + p)\n    db.execute(f\"DELETE FROM t WHERE id = {p}\")\n    return n\n    print(1)\n";
    let ps = problems(Language::Python, src);
    let got = ids(&ps, src);
    assert!(
        got.contains(&("duplicate-import", "import os".into())),
        "{got:?}"
    );
    assert!(got.contains(&("unused-variable", "x".into())), "{got:?}");
    assert!(
        !got.iter().any(|(i, t)| *i == "unused-variable" && t == "n"),
        "{got:?}"
    );
    assert!(got.contains(&("unused-parameter", "q".into())), "{got:?}");
    assert!(
        got.contains(&("unreachable-code", "print(1)".into())),
        "{got:?}"
    );
    assert_eq!(of(&ps, "empty-block").len(), 1, "{got:?}");
    assert_eq!(of(&ps, "empty-block")[0].severity, Severity::Warning);
    assert_eq!(of(&ps, "sql-concatenation").len(), 2, "{got:?}");
    assert!(of(&ps, "shadowed-variable").is_empty());
}

#[test]
fn js_ts_java_go() {
    let _g = all_languages();
    for lang in [Language::JavaScript, Language::TypeScript] {
        let src = "import a from 'a';\nimport a from 'a';\nfunction f(p) {\n  let x = 1;\n  try { g(); } catch (e) {}\n  db.query(\"SELECT * FROM t WHERE id = \" + p);\n  db.query(`SELECT * FROM t WHERE id = ${p}`);\n  db.query(\"SELECT * FROM t WHERE id = ?\", [p]);\n  return p;\n  h();\n  function hoisted() {}\n}\n";
        let ps = problems(lang, src);
        let got = ids(&ps, src);
        assert_eq!(of(&ps, "duplicate-import").len(), 1, "{lang:?} {got:?}");
        assert!(
            got.contains(&("unused-variable", "x".into())),
            "{lang:?} {got:?}"
        );
        assert!(
            got.contains(&("unreachable-code", "h();".into())),
            "{lang:?} {got:?}"
        );
        assert_eq!(of(&ps, "empty-block").len(), 1, "{lang:?} {got:?}");
        assert_eq!(of(&ps, "sql-concatenation").len(), 2, "{lang:?} {got:?}");
        assert!(!got.iter().any(|(_, t)| t == "p"), "{lang:?} {got:?}");
    }
    let src = "class A { int f(int p, int q) { int x = 1; try { g(); } catch (Exception e) {} return p; } }\n";
    let got = ids(&problems(Language::Java, src), src);
    assert!(got.contains(&("unused-variable", "x".into())), "{got:?}");
    assert!(got.contains(&("unused-parameter", "q".into())), "{got:?}");
    let src = "package m\nfunc f(p int) int {\n\tx := 1\n\treturn p\n\tg()\n}\n";
    let got = ids(&problems(Language::Go, src), src);
    assert!(got.contains(&("unused-variable", "x".into())), "{got:?}");
    assert!(got.contains(&("unreachable-code", "g()".into())), "{got:?}");
}

#[test]
fn no_false_positives_that_would_break_builds() {
    let _g = all_languages();
    // The same import in two modules / functions.
    let src = "mod a {\n    use super::*;\n}\nmod tests {\n    use super::*;\n}\n";
    assert!(of(&problems(Language::Rust, src), "duplicate-import").is_empty());
    let src = "def f():\n    import os\n    return os\n\ndef g():\n    import os\n    return os\n";
    assert!(of(&problems(Language::Python, src), "duplicate-import").is_empty());
    // Rust inline format arguments read the variable.
    let src = "fn f(n: u32) {\n    let name = \"x\";\n    println!(\"{name} {n:?}\");\n}\n";
    let ps = problems(Language::Rust, src);
    assert!(of(&ps, "unused-variable").is_empty(), "{:?}", ids(&ps, src));
    assert!(
        of(&ps, "unused-parameter").is_empty(),
        "{:?}",
        ids(&ps, src)
    );
    // `global x`: assigning it is not a dead local.
    let src = "count = 0\ndef bump():\n    global count\n    count = 1\n";
    assert!(of(&problems(Language::Python, src), "unused-variable").is_empty());
}

#[test]
fn every_inspection_has_an_id_and_title() {
    let mut seen = std::collections::HashSet::new();
    for i in all() {
        assert!(seen.insert(i.id()));
        assert!(!i.title().is_empty());
    }
    assert_eq!(seen.len(), 7);
}
