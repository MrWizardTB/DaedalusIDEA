use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use daedalus_lang::Language;
use daedalus_lang::edition::all_languages;
use daedalus_psi_core::{PsiFile, PsiKind};
use daedalus_psi_index::StubIndex;
use daedalus_psi_parser::parse;

use super::*;

/// Byte offset of the `n`-th (0-based) occurrence of `needle`.
fn nth(f: &PsiFile, needle: &str, n: usize) -> u32 {
    f.text().match_indices(needle).nth(n).expect(needle).0 as u32
}

/// The text of the line a definition points at.
fn def_line(f: &PsiFile, d: &Definition) -> String {
    match d {
        Definition::Local { name_range, .. } => {
            let l = f.line_of(name_range.start);
            f.text().lines().nth(l).unwrap().trim().to_owned()
        }
        Definition::Indexed { path, stub, .. } => format!("{}:{}", path.display(), stub.name),
    }
}

const RUST: &str = "fn helper(n: u32) -> u32 {\n    n\n}\n\nstruct Maze;\n\nimpl Maze {\n    fn solve(&self, depth: u32) -> u32 {\n        let x = depth;\n        let x = x + 1;\n        {\n            let x = 10;\n            helper(x);\n        }\n        self.walk(x)\n    }\n    fn walk(&self, n: u32) -> u32 { n }\n}\n";

#[test]
fn rust_locals_params_and_shadowing() {
    let _g = all_languages();
    let f = parse(Language::Rust, RUST);
    let def = |needle: &str, n: usize| {
        let d = goto_definition(&f, nth(&f, needle, n), None, None);
        assert_eq!(d.len(), 1, "{needle} #{n}: {d:?}");
        def_line(&f, &d[0])
    };
    // `n` in helper's body → its parameter.
    assert_eq!(def("n\n}", 0), "fn helper(n: u32) -> u32 {");
    assert_eq!(def("depth;", 0), "fn solve(&self, depth: u32) -> u32 {");
    // `x + 1` reads the first `x`; the inner block's `x` shadows; after
    // the block the second `x` is back.
    assert_eq!(def("x + 1", 0), "let x = depth;");
    assert_eq!(def("x);", 0), "let x = 10;");
    assert_eq!(def("x)\n", 0), "let x = x + 1;");
    // A file-level function and a method through `self.`.
    assert_eq!(def("helper(x)", 0), "fn helper(n: u32) -> u32 {");
    assert_eq!(def("walk(x)", 0), "fn walk(&self, n: u32) -> u32 { n }");
    // On a declaration: itself.
    let d = goto_definition(&f, nth(&f, "helper", 0), None, None);
    assert!(matches!(
        d[0],
        Definition::Local {
            kind: PsiKind::Function,
            ..
        }
    ));
    // Kinds.
    let Definition::Local { kind, .. } = &goto_definition(&f, nth(&f, "depth;", 0), None, None)[0]
    else {
        panic!()
    };
    assert_eq!(*kind, PsiKind::Parameter);
}

#[test]
fn rust_usages_in_file() {
    let _g = all_languages();
    let f = parse(Language::Rust, RUST);
    let ident = f.identifier_at(nth(&f, "x = x", 0)).unwrap();
    let target = resolve_local(&f, ident).unwrap();
    let uses = find_usages(&f, target);
    let lines: Vec<usize> = uses.iter().map(|u| f.line_of(u.range.start)).collect();
    // Declared on line 9, read in `self.walk(x)` on line 14 (not the
    // shadowing inner `x`).
    assert_eq!(lines, [9, 14]);
    assert!(uses[0].is_declaration && !uses[1].is_declaration);
    let helper = f
        .symbols()
        .into_iter()
        .find(|s| s.name == "helper")
        .unwrap();
    assert_eq!(find_usages(&f, helper.element).len(), 2);
    let param = f.identifier_at(nth(&f, "n: u32) -> u32 {\n", 0)).unwrap();
    // helper's `n` is not walk's `n`.
    assert_eq!(find_usages(&f, param).len(), 2);
}

#[test]
fn python_function_scope() {
    let _g = all_languages();
    let src = "LIMIT = 3\n\ndef run(items):\n    for item in items:\n        if item:\n            last = item\n    return last, LIMIT\n";
    let f = parse(Language::Python, src);
    let d = goto_definition(&f, nth(&f, "last,", 0), None, None);
    assert_eq!(def_line(&f, &d[0]), "last = item");
    let d = goto_definition(&f, nth(&f, "item\n", 0), None, None);
    assert_eq!(def_line(&f, &d[0]), "for item in items:");
    let d = goto_definition(&f, nth(&f, "LIMIT\n", 0), None, None);
    assert_eq!(def_line(&f, &d[0]), "LIMIT = 3");
    let d = goto_definition(&f, nth(&f, "items:", 0), None, None);
    assert!(matches!(
        d[0],
        Definition::Local {
            kind: PsiKind::Parameter,
            ..
        }
    ));
}

#[test]
fn javascript_block_scope() {
    let _g = all_languages();
    let src = "function main(a) {\n  let v = a;\n  if (a) {\n    let v = 2;\n    use(v);\n  }\n  return v;\n}\n";
    let f = parse(Language::JavaScript, src);
    let d = goto_definition(&f, nth(&f, "v);", 0), None, None);
    assert_eq!(def_line(&f, &d[0]), "let v = 2;");
    let d = goto_definition(&f, nth(&f, "v;\n}", 0), None, None);
    assert_eq!(def_line(&f, &d[0]), "let v = a;");
}

/// Distinct per run (tests of one run use distinct names).
fn unique() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos())
}

fn tmp(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("dd-psi-resolve-{}-{name}", unique()));
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn cross_file_through_the_index() {
    let _g = all_languages();
    let root = tmp("cross");
    std::fs::write(root.join("lib.py"), "def carve(seed):\n    return seed\n").unwrap();
    std::fs::write(
        root.join("main.py"),
        "from lib import carve\n\ndef go(carve2):\n    return carve(1)\n",
    )
    .unwrap();
    std::fs::write(root.join("other.py"), "def f(carve):\n    return carve\n").unwrap();
    let files = ["lib.py", "main.py", "other.py"].map(PathBuf::from);
    let mut idx = StubIndex::new();
    idx.refresh(
        &root,
        files.iter().map(PathBuf::as_path),
        &AtomicBool::new(false),
    );
    let main_src = std::fs::read_to_string(root.join("main.py")).unwrap();
    let f = parse(Language::Python, &main_src);
    let d = goto_definition(
        &f,
        nth(&f, "carve(1)", 0),
        Some(&idx),
        Some(Path::new("main.py")),
    );
    assert_eq!(d.len(), 1, "{d:?}");
    let Definition::Indexed {
        path,
        stub,
        heuristic,
    } = &d[0]
    else {
        panic!("{d:?}")
    };
    assert_eq!(
        (path.as_path(), stub.line, *heuristic),
        (Path::new("lib.py"), 0, true)
    );
    // Usages elsewhere: main.py's import and call; other.py's `carve` is a
    // parameter there, so it does not count.
    let uses = find_usages_across("carve", &root, &idx, Some(Path::new("lib.py")));
    let at: Vec<(String, usize)> = uses
        .iter()
        .map(|u| (u.path.display().to_string(), u.line))
        .collect();
    assert_eq!(at, [("main.py".into(), 0), ("main.py".into(), 3)]);
    assert!(uses.iter().all(|u| u.heuristic));
    assert!(resolve_cross_language(&f, Language::Python, 0, Some(&idx), Some(&root)).is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn sql_tables_in_strings_resolve_to_create_table() {
    let _g = all_languages();
    let root = tmp("sqlx");
    std::fs::create_dir_all(root.join("db")).unwrap();
    std::fs::write(
        root.join("db/schema.sql"),
        "-- schema\nCREATE TABLE users (id INTEGER PRIMARY KEY);\nCREATE TABLE IF NOT EXISTS orders (id int);\n",
    )
    .unwrap();
    let app = "def load(db):\n    return db.execute(\"SELECT * FROM users JOIN orders ON 1\")\n";
    std::fs::write(root.join("app.py"), app).unwrap();
    let files = ["db/schema.sql", "app.py"].map(PathBuf::from);
    let mut idx = StubIndex::new();
    idx.refresh(
        &root,
        files.iter().map(PathBuf::as_path),
        &AtomicBool::new(false),
    );
    assert!(
        idx.get(Path::new("db/schema.sql")).is_some(),
        "SQL is indexed"
    );
    let f = parse(Language::Python, app);
    let at = |needle: &str| app.find(needle).unwrap() as u32 + 1;
    let d = resolve_cross_language(&f, Language::Python, at("users"), Some(&idx), Some(&root));
    assert_eq!(d.len(), 1, "{d:?}");
    let Definition::Indexed {
        path,
        stub,
        heuristic,
    } = &d[0]
    else {
        panic!("{d:?}")
    };
    assert_eq!(
        (path.as_path(), stub.name.as_str(), stub.line, *heuristic),
        (Path::new("db/schema.sql"), "users", 1, true)
    );
    let d = resolve_cross_language(&f, Language::Python, at("orders"), Some(&idx), Some(&root));
    assert!(matches!(&d[..], [Definition::Indexed { stub, .. }] if stub.line == 2));
    // Not on a table name, or not in SQL: nothing.
    assert!(
        resolve_cross_language(&f, Language::Python, at("JOIN"), Some(&idx), Some(&root))
            .is_empty()
    );
    assert!(
        resolve_cross_language(&f, Language::Python, at("load"), Some(&idx), Some(&root))
            .is_empty()
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn container_hierarchy() {
    let _g = all_languages();
    let f = parse(Language::Rust, RUST);
    let tree = structure(&f);
    let top: Vec<&str> = tree.iter().map(|n| n.symbol.name.as_str()).collect();
    assert_eq!(top, ["helper", "Maze"]);
    let maze = &tree[1];
    let kids: Vec<&str> = maze
        .children
        .iter()
        .map(|n| n.symbol.name.as_str())
        .collect();
    assert_eq!(kids, ["solve", "walk"]);
    let walk = maze.children[1].symbol.element;
    let chain = containers(&f, walk);
    assert_eq!(chain.len(), 1);
    assert_eq!(f.kind(chain[0]), PsiKind::Impl);
    assert_eq!(members(&f, chain[0]).len(), 2);
}
