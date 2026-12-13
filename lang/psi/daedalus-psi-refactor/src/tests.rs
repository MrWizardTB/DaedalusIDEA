use std::sync::atomic::AtomicBool;

use daedalus_lang::edition::all_languages;
use daedalus_psi_parser::parse;

use super::*;

fn at(src: &str, needle: &str) -> u32 {
    src.find(needle).expect(needle) as u32
}

fn sel(src: &str, needle: &str) -> TextRange {
    let s = at(src, needle);
    TextRange::new(s, s + needle.len() as u32)
}

fn new_text(p: &RefactorPlan) -> String {
    apply(&p.changes[0].text, &p.changes[0].edits)
}

#[test]
fn rename_locals_exactly() {
    let _g = all_languages();
    let src =
        "fn a(x: i32) -> i32 {\n    let y = x + 1;\n    y * x\n}\nfn b(x: i32) -> i32 { x }\n";
    let f = parse(Language::Rust, src);
    let p = rename(&f, at(src, "x + 1"), "n", None).unwrap();
    assert!(!p.heuristic);
    assert_eq!(
        new_text(&p),
        "fn a(n: i32) -> i32 {\n    let y = n + 1;\n    y * n\n}\nfn b(x: i32) -> i32 { x }\n"
    );
    assert!(rename(&f, at(src, "x + 1"), "y", None).is_err(), "clash");
    assert!(rename(&f, at(src, "x + 1"), "fn", None).is_err(), "keyword");
    // JS parameters (formal_parameters) are locals too.
    let src = "function f(a, b) { return a + b; }\nfunction g(a) { return a; }\n";
    let f = parse(Language::JavaScript, src);
    let p = rename(&f, at(src, "a + b"), "first", None).unwrap();
    assert_eq!(
        new_text(&p),
        "function f(first, b) { return first + b; }\nfunction g(a) { return a; }\n"
    );
}

#[test]
fn rename_across_project_is_heuristic() {
    let _g = all_languages();
    let root = std::env::temp_dir().join(format!(
        "dd-refactor-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let lib = "def carve(seed):\n    return seed\n";
    std::fs::write(root.join("lib.py"), lib).unwrap();
    std::fs::write(root.join("main.py"), "from lib import carve\ncarve(1)\n").unwrap();
    std::fs::write(root.join("other.py"), "def f(carve):\n    return carve\n").unwrap();
    let mut idx = StubIndex::new();
    let files = ["lib.py", "main.py", "other.py"].map(PathBuf::from);
    idx.refresh(
        &root,
        files.iter().map(PathBuf::as_path),
        &AtomicBool::new(false),
    );
    let f = parse(Language::Python, lib);
    // main.py is open with an unsaved change.
    let open = |p: &Path| {
        p.ends_with("main.py")
            .then(|| "from lib import carve\ncarve(2)\n".to_owned())
    };
    let project = Project {
        root: &root,
        index: &idx,
        this: Some(Path::new("lib.py")),
        open_text: &open,
    };
    let p = rename(&f, at(lib, "carve"), "cut", Some(&project)).unwrap();
    assert!(p.heuristic);
    assert_eq!(
        p.changes.len(),
        2,
        "lib.py and main.py, not other.py's parameter"
    );
    assert_eq!(new_text(&p), "def cut(seed):\n    return seed\n");
    let main = &p.changes[1];
    assert_eq!(main.path.as_deref(), Some(Path::new("main.py")));
    assert_eq!(
        apply(&main.text, &main.edits),
        "from lib import cut\ncut(2)\n"
    );
    assert_eq!(p.notes.len(), 1);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn extract_variable_per_language() {
    let _g = all_languages();
    let cases = [
        (
            Language::Rust,
            "fn f() {\n    g(1 + 2);\n}\n",
            "1 + 2",
            "fn f() {\n    let sum = 1 + 2;\n    g(sum);\n}\n",
        ),
        (
            Language::JavaScript,
            "function f() {\n  g(1 + 2);\n}\n",
            "1 + 2",
            "function f() {\n  const sum = 1 + 2;\n  g(sum);\n}\n",
        ),
        (
            Language::TypeScript,
            "function f() {\n  g(1 + 2);\n}\n",
            "1 + 2",
            "function f() {\n  const sum = 1 + 2;\n  g(sum);\n}\n",
        ),
        (
            Language::Python,
            "def f():\n    g(1 + 2)\n",
            "1 + 2",
            "def f():\n    sum = 1 + 2\n    g(sum)\n",
        ),
        (
            Language::Go,
            "package m\nfunc f() {\n\tg(1 + 2)\n}\n",
            "1 + 2",
            "package m\nfunc f() {\n\tsum := 1 + 2\n\tg(sum)\n}\n",
        ),
        (
            Language::Java,
            "class A { void f() {\n    g(1 + 2);\n} }\n",
            "1 + 2",
            "class A { void f() {\n    var sum = 1 + 2;\n    g(sum);\n} }\n",
        ),
        (
            Language::Kotlin,
            "fun f() {\n    g(1 + 2)\n}\n",
            "1 + 2",
            "fun f() {\n    val sum = 1 + 2\n    g(sum)\n}\n",
        ),
    ];
    for (lang, src, expr, want) in cases {
        let f = parse(lang, src);
        let p =
            extract_variable(&f, sel(src, expr), "sum").unwrap_or_else(|e| panic!("{lang:?}: {e}"));
        let out = new_text(&p);
        assert_eq!(out, want, "{lang:?}");
        let s = p.select.unwrap();
        assert_eq!(&out[s.as_range()], "sum", "{lang:?}");
    }
    let src = "fn f() {\n    g(1 + 2);\n}\n";
    let f = parse(Language::Rust, src);
    assert!(
        extract_variable(&f, sel(src, "1 +"), "x").is_err(),
        "partial"
    );
    assert!(
        extract_variable(&f, sel(src, "g(1 + 2);"), "x").is_err(),
        "statement"
    );
    // A statement inside a one-line block: declared just before it.
    let src = "fn f() {\n    for i in 0..3 { g(i * 2); }\n}\n";
    let f = parse(Language::Rust, src);
    let p = extract_variable(&f, sel(src, "i * 2"), "x").unwrap();
    assert_eq!(
        new_text(&p),
        "fn f() {\n    for i in 0..3 { let x = i * 2; g(x); }\n}\n"
    );
    // Uses a name bound inside the statement.
    let src = "fn f() {\n    if let Some(v) = o { g(v) } else { 0 };\n}\n";
    let f = parse(Language::Rust, src);
    assert!(extract_variable(&f, sel(src, "g(v)"), "x").is_err());
}

#[test]
fn extract_function_rust_python_js() {
    let _g = all_languages();
    let src = "fn main() {\n    let a: i32 = 1;\n    let b = 2;\n    let c = a + b;\n    println!(\"{}\", c);\n    let d = c * 2;\n    show(d);\n}\n";
    let f = parse(Language::Rust, src);
    let p = extract_function(
        &f,
        sel(src, "let c = a + b;\n    println!(\"{}\", c);"),
        "sum",
    )
    .unwrap();
    assert_eq!(
        new_text(&p),
        "fn main() {\n    let a: i32 = 1;\n    let b = 2;\n    let c = sum(a, b);\n    let d = c * 2;\n    show(d);\n}\n\nfn sum(a: i32, b: _) -> _ {\n    let c = a + b;\n    println!(\"{}\", c);\n    c\n}\n"
    );
    assert_eq!(p.notes.len(), 2);

    let src = "def main():\n    a = 1\n    b = a * 2\n    print(b)\n    return b\n";
    let f = parse(Language::Python, src);
    let p = extract_function(&f, sel(src, "b = a * 2\n    print(b)"), "double").unwrap();
    assert_eq!(
        new_text(&p),
        "def main():\n    a = 1\n    b = double(a)\n    return b\n\n\ndef double(a):\n    b = a * 2\n    print(b)\n    return b\n"
    );

    let src = "function main() {\n  const a = 1;\n  log(a);\n  log(a + 1);\n}\n";
    let f = parse(Language::JavaScript, src);
    let p = extract_function(&f, sel(src, "log(a);\n  log(a + 1);"), "logTwice").unwrap();
    assert_eq!(
        new_text(&p),
        "function main() {\n  const a = 1;\n  logTwice(a);\n}\n\nfunction logTwice(a) {\n  log(a);\n  log(a + 1);\n}\n"
    );

    // Limits.
    let src = "fn f(x: i32) -> i32 {\n    if x > 0 { return 1; }\n    x\n}\n";
    let f = parse(Language::Rust, src);
    assert!(extract_function(&f, sel(src, "if x > 0 { return 1; }"), "g").is_err());
    let src = "fn f() {\n    let mut x = 1;\n    x = 2;\n    show(x);\n}\n";
    let f = parse(Language::Rust, src);
    assert!(
        extract_function(&f, sel(src, "x = 2;"), "g").is_err(),
        "assigns outer"
    );
    assert!(
        extract_function(&f, sel(src, "x = 2"), "g").is_err(),
        "not whole statements"
    );
}

// ---- move -------------------------------------------------------------------

/// A temp project with `files`; moves the item at `needle` of `from` to
/// `to` and returns every file's new text (by path) and the plan.
fn move_in(
    files: &[(&str, &str)],
    from: &str,
    needle: &str,
    to: &str,
) -> Result<(std::collections::BTreeMap<String, String>, RefactorPlan), String> {
    let root = std::env::temp_dir().join(format!(
        "dd-move-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let _ = std::fs::remove_dir_all(&root);
    for (p, t) in files {
        let abs = root.join(p);
        std::fs::create_dir_all(abs.parent().unwrap()).unwrap();
        std::fs::write(abs, t).unwrap();
    }
    let mut idx = StubIndex::new();
    let rels: Vec<PathBuf> = files.iter().map(|(p, _)| PathBuf::from(p)).collect();
    idx.refresh(
        &root,
        rels.iter().map(PathBuf::as_path),
        &AtomicBool::new(false),
    );
    let src = files.iter().find(|(p, _)| *p == from).unwrap().1;
    let f = parse(Language::from_path(Path::new(from)), src);
    let open_text = |_: &Path| None;
    let project = Project {
        root: &root,
        index: &idx,
        this: Some(Path::new(from)),
        open_text: &open_text,
    };
    let result = move_symbol(&f, at(src, needle), Path::new(to), &project);
    let _ = std::fs::remove_dir_all(&root);
    let plan = result?;
    let mut out = std::collections::BTreeMap::new();
    for c in &plan.changes {
        let key = c
            .path
            .as_ref()
            .map_or(from.to_owned(), |p| p.display().to_string());
        out.insert(key, apply(&c.text, &c.edits));
    }
    Ok((out, plan))
}

#[test]
fn move_rust_item_fixes_use_paths() {
    let _g = all_languages();
    let (out, plan) = move_in(
        &[
            (
                "src/main.rs",
                "mod geo;\nmod shapes;\nuse crate::geo::{area, Point};\n\nfn main() {\n    area(Point { x: 1 });\n}\n",
            ),
            (
                "src/geo.rs",
                "use std::fmt;\n\npub struct Point {\n    pub x: i32,\n}\n\n/// Area.\n#[inline]\npub fn area(p: Point) -> i32 {\n    let _ = fmt::Error;\n    p.x\n}\n",
            ),
            ("src/shapes.rs", "pub struct Circle;\n"),
            (
                "src/other.rs",
                "pub fn f() -> i32 {\n    crate::geo::area(crate::geo::Point { x: 2 })\n}\n",
            ),
        ],
        "src/geo.rs",
        "area(p",
        "src/shapes.rs",
    )
    .unwrap();
    assert!(plan.heuristic);
    assert_eq!(
        out["src/geo.rs"],
        "pub struct Point {\n    pub x: i32,\n}\n"
    );
    assert_eq!(
        out["src/shapes.rs"],
        "use std::fmt;\nuse crate::geo::Point;\n\npub struct Circle;\n\n/// Area.\n#[inline]\npub fn area(p: Point) -> i32 {\n    let _ = fmt::Error;\n    p.x\n}\n"
    );
    assert_eq!(
        out["src/main.rs"],
        "mod geo;\nmod shapes;\nuse crate::geo::Point;\nuse crate::shapes::area;\n\nfn main() {\n    area(Point { x: 1 });\n}\n"
    );
    assert_eq!(
        out["src/other.rs"],
        "pub fn f() -> i32 {\n    crate::shapes::area(crate::geo::Point { x: 2 })\n}\n"
    );
}

#[test]
fn move_rust_private_item_still_used_gets_imported_back() {
    let _g = all_languages();
    let (out, plan) = move_in(
        &[
            ("src/lib.rs", "mod a;\nmod b;\n"),
            ("src/a.rs", "fn twice(x: i32) -> i32 {\n    x * 2\n}\n\npub fn four() -> i32 {\n    twice(2)\n}\n"),
            ("src/b.rs", "use crate::a::four;\n\npub fn eight() -> i32 {\n    four() * 2\n}\n"),
        ],
        "src/a.rs",
        "twice(x",
        "src/b.rs",
    )
    .unwrap();
    assert_eq!(
        out["src/a.rs"],
        "use crate::b::twice;\n\npub fn four() -> i32 {\n    twice(2)\n}\n"
    );
    assert!(out["src/b.rs"].contains("\n\npub(crate) fn twice(x: i32) -> i32 {\n    x * 2\n}\n"));
    assert!(plan.notes.iter().any(|n| n.contains("pub(crate)")));
}

#[test]
fn move_python_function_fixes_imports() {
    let _g = all_languages();
    let (out, plan) = move_in(
        &[
            ("pkg/__init__.py", ""),
            (
                "pkg/util.py",
                "import os\n\n\ndef helper():\n    return 1\n\n\ndef carve(n):\n    return os.sep * n + str(helper())\n\n\ndef main():\n    return carve(2)\n",
            ),
            ("pkg/walls.py", "WIDTH = 3\n"),
            (
                "app.py",
                "from pkg.util import carve, main\nimport pkg.util\n\nprint(carve(1), pkg.util.carve(2))\n",
            ),
        ],
        "pkg/util.py",
        "carve(n)",
        "pkg/walls.py",
    )
    .unwrap();
    assert_eq!(
        out["pkg/util.py"],
        "import os\nfrom pkg.walls import carve\n\n\ndef helper():\n    return 1\n\n\ndef main():\n    return carve(2)\n"
    );
    assert_eq!(
        out["pkg/walls.py"],
        "import os\nfrom pkg.util import helper\n\nWIDTH = 3\n\n\ndef carve(n):\n    return os.sep * n + str(helper())\n"
    );
    assert_eq!(
        out["app.py"],
        "from pkg.util import main\nfrom pkg.walls import carve\nimport pkg.util\nimport pkg.walls\n\nprint(carve(1), pkg.walls.carve(2))\n"
    );
    assert!(plan.notes.iter().any(|n| n.contains("circular")));
}

#[test]
fn move_ts_export_fixes_relative_imports() {
    let _g = all_languages();
    let (out, _) = move_in(
        &[
            (
                "src/math.ts",
                "import { round } from './num';\n\nexport function area(w: number, h: number): number {\n  return round(w * h);\n}\n\nexport const PI = 3;\n",
            ),
            ("src/num.ts", "export function round(x: number): number {\n  return Math.round(x);\n}\n"),
            ("src/geo/shapes.ts", "export const NAME = 'shapes';\n"),
            ("src/app.ts", "import { area, PI } from './math';\n\nconsole.log(area(2, 3), PI);\n"),
        ],
        "src/math.ts",
        "area(w",
        "src/geo/shapes.ts",
    )
    .unwrap();
    assert_eq!(out["src/math.ts"], "export const PI = 3;\n");
    assert_eq!(
        out["src/geo/shapes.ts"],
        "import { round } from '../num';\n\nexport const NAME = 'shapes';\n\nexport function area(w: number, h: number): number {\n  return round(w * h);\n}\n"
    );
    assert_eq!(
        out["src/app.ts"],
        "import { PI } from './math';\nimport { area } from './geo/shapes';\n\nconsole.log(area(2, 3), PI);\n"
    );
}

#[test]
fn move_refuses_what_it_cannot_do() {
    let _g = all_languages();
    let files = [
        ("src/a.rs", "pub fn f() {}\n"),
        ("src/b.rs", "pub fn f() {}\n"),
    ];
    let err = |to: &str| move_in(&files, "src/a.rs", "f()", to).unwrap_err();
    assert!(err("src/missing.rs").contains("create it first"));
    assert!(err("src/a.rs").contains("already in that file"));
    assert!(err("src/b.rs").contains("already declares f"));
    assert!(err("src/b.py").contains(".rs"));
}
