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
    assert!(move_symbol(&f, 0, Path::new("x.rs")).is_err());
}
