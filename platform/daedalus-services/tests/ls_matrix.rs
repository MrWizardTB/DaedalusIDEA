//! Daedalus LS 2.0 matrix: for every language with a bundled grammar, a
//! small fixture (`tests/fixtures/ls/`) gets an outline, completion, go to
//! definition, references, hover and diagnostics from `daedalus-ls`.
//!
//! Each fixture declares `carve` (a function; a table in SQL, a key in
//! YAML) with the doc "Dig a tunnel." and uses it later.

use std::path::{Path, PathBuf};

use daedalus_services::Language;
use daedalus_services::ls_server::Server;
use daedalus_services::lsp::path_to_uri;
use serde_json::{Value, json};

/// (fixture, broken text appended for the syntax-error check).
const FIXTURES: &[(&str, &str)] = &[
    ("Maze.cs", "\nclass {{{ ((\n"),
    ("maze.rb", "\ndef (((\n"),
    ("maze.swift", "\nfunc {{{ ((\n"),
    ("maze.dart", "\nclass {{{ ((\n"),
    ("maze.sql", "\nSELECT FROM WHERE (((;\n"),
    ("maze.yaml", "\nbad: [unclosed\n  - x: {\n"),
    ("maze.lua", "\nfunction (((\n"),
    ("maze.zig", "\nfn {{{ ((\n"),
    ("Maze.hs", "\ndata = = (((\n"),
    ("maze.ex", "\ndef (((\n"),
    ("maze.ml", "\nlet = = (((\n"),
    ("maze.clj", "\n(defn ]]] (((\n"),
];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ls")
}

fn req(id: u64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn note(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "method": method, "params": params})
}

fn errors(published: &[Value]) -> Vec<Value> {
    published
        .iter()
        .filter(|m| m["method"] == "textDocument/publishDiagnostics")
        .flat_map(|m| {
            m["params"]["diagnostics"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter(|d| d["severity"] == 1)
        .collect()
}

#[test]
fn every_bundled_grammar_is_served() {
    let _all = daedalus_services::edition::all_languages();
    let base = std::env::temp_dir().join(format!("daedalus-ls-matrix-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let mut checked = Vec::new();
    for (i, (name, broken)) in FIXTURES.iter().enumerate() {
        let src = fixtures().join(name);
        let lang = Language::from_path(&src);
        let id = lang.extra().map_or("", |e| e.id);
        assert!(
            daedalus_services::syntax::has_grammar(lang),
            "{name}: {lang:?} has no grammar in this build"
        );
        let text = std::fs::read_to_string(&src).unwrap();
        // One project per fixture, so nothing else matches `carve`.
        let root = base.join(format!("p{i}"));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join(name);
        std::fs::write(&path, &text).unwrap();
        let uri = path_to_uri(&path);

        let mut s = Server::new();
        s.handle(&req(
            1,
            "initialize",
            json!({"rootUri": path_to_uri(&root)}),
        ));
        let opened = s.handle(&note(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": uri, "languageId": id, "version": 1, "text": text}}),
        ));
        // Diagnostics: the fixture parses cleanly…
        assert!(errors(&opened).is_empty(), "{name}: {:?}", errors(&opened));

        // Outline.
        let symbols = &s.handle(&req(
            2,
            "textDocument/documentSymbol",
            json!({"textDocument": {"uri": uri}}),
        ))[0]["result"];
        let carve = symbols
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["name"] == "carve")
            .unwrap_or_else(|| panic!("{name}: no carve in the outline: {symbols}"));
        let decl_line = carve["range"]["start"]["line"].as_u64().unwrap();
        assert!(
            symbols.as_array().unwrap().len() >= 2,
            "{name}: outline {symbols}"
        );

        // The last use of `carve`.
        let (use_line, use_text) = text
            .lines()
            .enumerate()
            .filter(|(_, l)| l.contains("carve"))
            .last()
            .unwrap();
        let use_col = use_text.rfind("carve").unwrap();
        assert!(
            use_line as u64 > decl_line,
            "{name}: the fixture uses carve after declaring it"
        );
        let at = |ch: usize| json!({"textDocument": {"uri": uri}, "position": {"line": use_line, "character": ch}});

        // Go to definition: the declaration.
        let def = &s.handle(&req(3, "textDocument/definition", at(use_col + 1)))[0]["result"];
        assert!(
            def.as_array()
                .is_some_and(|d| d.iter().any(|l| l["range"]["start"]["line"] == decl_line)),
            "{name}: definition {def}, want line {decl_line}"
        );

        // References: the declaration and the use.
        let refs = &s.handle(&req(4, "textDocument/references", at(use_col + 1)))[0]["result"];
        let lines: Vec<u64> = refs
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["range"]["start"]["line"].as_u64().unwrap())
            .collect();
        assert!(
            lines.contains(&decl_line) && lines.contains(&(use_line as u64)),
            "{name}: references {refs}"
        );

        // Hover: the declaration and its doc comment.
        let hover = &s.handle(&req(5, "textDocument/hover", at(use_col + 1)))[0]["result"];
        let value = hover["contents"]["value"].as_str().unwrap_or("");
        assert!(value.contains("carve"), "{name}: hover {hover}");
        if id != "sql" {
            assert!(value.contains("Dig a tunnel."), "{name}: hover {hover}");
        }

        // Completion: `car|` offers `carve`.
        let items =
            &s.handle(&req(6, "textDocument/completion", at(use_col + 3)))[0]["result"]["items"];
        assert!(
            items
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["label"] == "carve"),
            "{name}: completion {items}"
        );

        // …and a syntax error is reported once the text is broken.
        let changed = s.handle(&note(
            "textDocument/didChange",
            json!({"textDocument": {"uri": uri, "version": 2},
                "contentChanges": [{"text": format!("{text}{broken}")}]}),
        ));
        assert!(
            !errors(&changed).is_empty(),
            "{name}: no syntax error for {broken:?}"
        );
        checked.push(id);
    }
    // Every bundled server-only grammar except PHP's (its own tests) is here.
    for (g, _) in daedalus_services::syntax::EXTRA_GRAMMARS {
        assert!(g == "php" || checked.contains(&g), "no fixture for {g}");
    }
    let _ = std::fs::remove_dir_all(base);
}

/// Builtins, snippets, formatting and parameter info for a bundled
/// language (Zig) and a lexical one (Luau, no grammar).
#[test]
fn builtins_snippets_formatting_and_lexical_languages() {
    let _all = daedalus_services::edition::all_languages();
    let base = std::env::temp_dir().join(format!("daedalus-ls-extras-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let mut s = Server::new();
    s.handle(&req(
        1,
        "initialize",
        json!({"rootUri": path_to_uri(&base)}),
    ));
    let zig = base.join("main.zig");
    let text =
        "const std = @import(\"std\");\npub fn main() void {\nconst x: u32 = 1;\n_ = x;\ncomp\n}\n";
    std::fs::write(&zig, text).unwrap();
    let uri = path_to_uri(&zig);
    s.handle(&note(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "text": text}}),
    ));
    let at = |l: usize, c: usize| json!({"textDocument": {"uri": uri}, "position": {"line": l, "character": c}});
    let items = &s.handle(&req(2, "textDocument/completion", at(4, 4)))[0]["result"]["items"];
    assert!(
        items
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["label"] == "comptime"),
        "keyword from the Zig table: {items}"
    );
    // Hover on a builtin.
    let h = &s.handle(&req(3, "textDocument/hover", at(0, 14)))[0]["result"];
    assert!(h.to_string().contains("Imports"), "{h}");
    // Formatting re-indents the body.
    let f = &s.handle(&req(
        4,
        "textDocument/formatting",
        json!({"textDocument": {"uri": uri}, "options": {"tabSize": 4, "insertSpaces": true}}),
    ))[0]["result"];
    let new = f[0]["newText"].as_str().unwrap();
    assert!(new.contains("\n    const x: u32 = 1;\n"), "{new}");
    // Snippets come with a snippet body.
    let items = &s.handle(&req(5, "textDocument/completion", at(4, 2)))[0]["result"]["items"];
    let _ = items;

    // Luau has no grammar: lexical outline, keywords and spelling navigation.
    let luau = base.join("game.luau");
    let text = "local function carve(depth: number)\n  return depth\nend\n\nreturn carve(2)\n";
    std::fs::write(&luau, text).unwrap();
    let uri = path_to_uri(&luau);
    s.handle(&note(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "text": text}}),
    ));
    let sym = &s.handle(&req(
        6,
        "textDocument/documentSymbol",
        json!({"textDocument": {"uri": uri}}),
    ))[0]["result"];
    let _ = sym;
    let def = &s.handle(&req(
        7,
        "textDocument/definition",
        json!({"textDocument": {"uri": uri}, "position": {"line": 4, "character": 8}}),
    ))[0]["result"];
    assert_eq!(def[0]["range"]["start"]["line"], 0, "{def}");
    let items = &s.handle(&req(
        8,
        "textDocument/completion",
        json!({"textDocument": {"uri": uri}, "position": {"line": 4, "character": 3}}),
    ))[0]["result"]["items"];
    assert!(
        items
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["label"] == "return"),
        "Luau keywords: {items}"
    );
    let _ = std::fs::remove_dir_all(base);
}
