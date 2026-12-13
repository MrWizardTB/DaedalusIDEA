use daedalus_lang::Language;
use daedalus_lang::buffer::TextBuffer;
use daedalus_lang::edition::all_languages;
use daedalus_psi_core::{PsiElement, PsiFile, PsiKind, PsiScope};

use super::*;

fn syms(f: &PsiFile) -> Vec<(String, PsiKind, Option<String>)> {
    f.symbols()
        .into_iter()
        .map(|s| {
            let c = s.container.and_then(|c| f.name(c)).map(str::to_owned);
            (s.name, s.kind, c)
        })
        .collect()
}

fn at(f: &PsiFile, needle: &str) -> u32 {
    f.text().find(needle).expect(needle) as u32
}

fn s(name: &str, kind: PsiKind, container: Option<&str>) -> (String, PsiKind, Option<String>) {
    (name.into(), kind, container.map(Into::into))
}

const RUST: &str = "use std::fmt;\n\nstruct Maze {\n    width: u32,\n}\n\nimpl Maze {\n    fn solve(&self, depth: u32) -> u32 {\n        let steps = depth * 2;\n        helper(steps)\n    }\n}\n\nfn helper(n: u32) -> u32 {\n    n\n}\n";

#[test]
fn rust_structure() {
    let _g = all_languages();
    let f = parse(Language::Rust, RUST);
    assert_eq!(f.language(), "Rust");
    assert!(!f.has_errors(), "{}", f.dump());
    use PsiKind::*;
    assert_eq!(
        syms(&f),
        [
            s("Maze", Struct, None),
            s("width", Field, Some("Maze")),
            s("solve", Method, Some("Maze")),
            s("helper", Function, None),
        ]
    );
    assert!(f.elements().any(|e| f.kind(e) == Import));
    let imp = f.elements().find(|e| f.kind(*e) == Impl).unwrap();
    assert_eq!(f.name(imp), Some("Maze"));
    // `steps` in the call: identifier → arguments → call → block → method.
    let use_ = f.element_at(at(&f, "steps)"));
    assert_eq!(f.kind(use_), Identifier);
    assert!(!f.is_binding(use_));
    let kinds: Vec<PsiKind> = f.ancestors(use_).map(|a| f.kind(a)).collect();
    assert_eq!(
        kinds,
        [Other, Call, Block, Method, Block, Impl, File],
        "{}",
        f.dump()
    );
    let call = f.ancestors(use_).nth(1).unwrap();
    assert_eq!(f.name(call), Some("helper"));
    // Bindings: the parameter in the method, the local in its block.
    let depth = f.element_at(at(&f, "depth:"));
    assert!(f.is_binding(depth));
    assert_eq!(f.kind(f.binding_scope(depth).unwrap()), Method);
    let steps = f.element_at(at(&f, "steps ="));
    assert!(f.is_binding(steps));
    assert_eq!(f.kind(f.binding_scope(steps).unwrap()), Block);
    let found = PsiScope::at(&f, at(&f, "steps)"))
        .chain()
        .find_map(|sc| sc.lookup("steps", at(&f, "steps)")));
    assert_eq!(found, Some(steps));
    let param = f.parent(depth).unwrap();
    assert_eq!((f.kind(param), f.name(param)), (Parameter, Some("depth")));
}

const PYTHON: &str = "import os\n\nclass Cell:\n    size = 3\n\n    def open(self, door):\n        key = door + 1\n        if key:\n            inner = key\n        return inner\n\ndef main():\n    c = Cell()\n    c.open(2)\n";

#[test]
fn python_structure() {
    let _g = all_languages();
    let f = parse(Language::Python, PYTHON);
    assert!(!f.has_errors());
    use PsiKind::*;
    assert_eq!(
        syms(&f),
        [
            s("Cell", Class, None),
            s("size", Field, Some("Cell")),
            s("open", Method, Some("Cell")),
            s("main", Function, None),
        ],
        "{}",
        f.dump()
    );
    // Python scopes are functions: `inner` bound in the `if` is visible
    // after it.
    let inner = f.element_at(at(&f, "inner ="));
    assert!(f.is_binding(inner));
    assert_eq!(f.kind(f.binding_scope(inner).unwrap()), Method);
    let door = f.element_at(at(&f, "door)"));
    assert!(f.is_binding(door));
    let calls: Vec<&str> = f
        .elements()
        .filter(|e| f.kind(*e) == Call)
        .filter_map(|e| f.name(e))
        .collect();
    assert_eq!(calls, ["Cell", "open"]);
    assert_eq!(f.elements().filter(|e| f.kind(*e) == Import).count(), 1);
}

const JS: &str = "import { x } from \"./x.js\";\n\nclass Maze {\n  solve(n) {\n    const k = n + 1;\n    return k;\n  }\n}\n\nfunction main() {\n  const m = new Maze();\n  m.solve(3);\n}\n\nconst VERSION = \"1\";\n";

#[test]
fn javascript_structure() {
    let _g = all_languages();
    let f = parse(Language::JavaScript, JS);
    assert!(!f.has_errors());
    use PsiKind::*;
    assert_eq!(
        syms(&f),
        [
            s("Maze", Class, None),
            s("solve", Method, Some("Maze")),
            s("main", Function, None),
            s("VERSION", Variable, None),
        ],
        "{}",
        f.dump()
    );
    let k = f.element_at(at(&f, "k ="));
    assert_eq!(f.kind(f.binding_scope(k).unwrap()), Block);
    let n = f.element_at(at(&f, "n)"));
    assert_eq!(f.kind(f.binding_scope(n).unwrap()), Method);
    let calls: Vec<&str> = f
        .elements()
        .filter(|e| f.kind(*e) == Call)
        .filter_map(|e| f.name(e))
        .collect();
    assert_eq!(calls, ["Maze", "solve"]);
    assert_eq!(
        f.elements().filter(|e| f.kind(*e) == StringLiteral).count(),
        2
    );
}

#[test]
fn syntax_errors_stay_local() {
    let _g = all_languages();
    let f = parse(
        Language::Rust,
        "fn a() {\n    let x = ;\n}\n\nfn b() -> u32 {\n    1\n}\n",
    );
    assert!(f.has_errors());
    let names: Vec<String> = f.symbols().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["a", "b"], "{}", f.dump());
    let err = f.errors().next().unwrap();
    assert!(f.ancestors(err).any(|a| f.name(a) == Some("a")));
}

#[test]
fn incremental_edits_match_a_fresh_parse() {
    let _g = all_languages();
    let mut doc = PsiDocument::new(Language::Rust, "fn a() {}\n");
    assert!(doc.is_parsed());
    let v0 = doc.psi();
    assert_eq!(v0.version(), 0);
    // Cached until the next edit.
    assert!(std::sync::Arc::ptr_eq(&v0, &doc.psi()));
    let changed = doc.edit(10..10, "fn b(x: u8) {}\n");
    assert!(!changed.is_empty());
    let changed = doc.edit(3..4, "alpha");
    assert!(changed.iter().any(|r| r.start <= 3 && r.end >= 8));
    let f = doc.psi();
    assert_eq!(f.version(), 2);
    let names: Vec<String> = f.symbols().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["alpha", "b"]);
    // A run of edits, including ones that break and repair the syntax.
    let steps: [(std::ops::Range<usize>, &str); 6] = [
        (0..0, "// head\n"),
        (17..17, "{"),
        (17..18, ""),
        (
            doc.rope().len_bytes() - 1..doc.rope().len_bytes() - 1,
            "struct S;",
        ),
        (0..8, ""),
        (3..3, "ü"),
    ];
    for (r, t) in steps {
        doc.edit(r, t);
        let fresh = parse(Language::Rust, &doc.text());
        assert_eq!(doc.psi().dump(), fresh.dump(), "after {t:?}");
    }
}

#[test]
fn follows_an_editor_buffer() {
    let _g = all_languages();
    let mut buf = TextBuffer::from_text("def f():\n    pass\n");
    let mut doc = PsiDocument::new(Language::Python, &buf.rope().to_string());
    buf.take_edits();
    buf.insert(buf.len_chars(), "def g():\n    pass\n");
    let edits = buf.take_edits();
    doc.sync(buf.rope(), &edits);
    let names: Vec<String> = doc.psi().symbols().into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["f", "g"]);
}

#[test]
fn ctrl_w_is_the_editor_behaviour() {
    let _g = all_languages();
    let src = "fn main() {\n    let total = add(1, 2) * 3;\n}\n";
    let doc = PsiDocument::new(Language::Rust, src);
    let c = src.find("add").unwrap();
    let mut sel = c..c;
    let mut seen = Vec::new();
    while let Some(next) = doc.extend_selection(sel.clone()) {
        seen.push(doc.rope().slice(next.clone()).to_string());
        sel = next;
    }
    assert_eq!(
        &seen[..4],
        [
            "add",
            "add(1, 2)",
            "add(1, 2) * 3",
            "let total = add(1, 2) * 3;"
        ]
    );
    // The PSI-only variant follows elements too.
    let mut doc = doc;
    let f = doc.psi();
    let at = src.find("add").unwrap() as u32;
    let first =
        daedalus_psi_core::select::extend_selection(&f, daedalus_psi_core::TextRange::empty(at))
            .unwrap();
    assert_eq!(f.slice(first), "add");
}

#[test]
fn languages_without_a_grammar_are_lexical() {
    let _g = all_languages();
    // Crystal: Ruby-like, no grammar compiled in.
    let ruby = Language::named("Crystal").expect("crystal is a known language");
    assert!(!has_grammar(ruby));
    let mut doc = PsiDocument::new(ruby, "class A\n  def go(x)\n    x\n  end\nend\n");
    assert!(!doc.is_parsed());
    let f = doc.psi();
    assert_eq!(f.raw_kind(PsiElement::ROOT), "lexical");
    let names: Vec<(String, PsiKind)> = f.symbols().into_iter().map(|s| (s.name, s.kind)).collect();
    assert_eq!(
        names,
        [("A".into(), PsiKind::Class), ("go".into(), PsiKind::Method)]
    );
    doc.edit(0..0, "# c\n");
    assert_eq!(doc.psi().version(), 1);
    // Plain text works too.
    let p = parse(Language::PlainText, "just (some) words");
    assert!(p.len() > 1);
}

/// 10k lines of Rust: a one-char edit re-parses in < 5 ms.
#[test]
#[cfg_attr(debug_assertions, ignore = "release only (timing)")]
fn one_char_edit_reparse_is_fast() {
    let _g = all_languages();
    let mut src = String::new();
    for i in 0..2500 {
        src.push_str(&format!(
            "fn f{i}(a: u32) -> u32 {{\n    let b = a + {i};\n    b * 2\n}}\n"
        ));
    }
    assert_eq!(src.lines().count(), 10_000);
    let mut doc = PsiDocument::new(Language::Rust, &src);
    let mid = src.find("a + 1250;").unwrap() + 4;
    let mut times = Vec::new();
    for k in 0..21 {
        let t = std::time::Instant::now();
        if k % 2 == 0 {
            doc.edit(mid..mid, "7");
        } else {
            doc.edit(mid..mid + 1, "");
        }
        times.push(t.elapsed());
    }
    times.sort();
    let median = times[times.len() / 2];
    let t = std::time::Instant::now();
    let f = doc.psi();
    let build = t.elapsed();
    eprintln!(
        "reparse median {median:?} (max {:?}); PSI build {build:?} for {} elements",
        times.last().unwrap(),
        f.len()
    );
    assert!(
        median < std::time::Duration::from_millis(5),
        "median {median:?}"
    );
}

/// Every class / function the outline index (Search Everywhere before
/// PSI) finds is a type or callable symbol of the PSI too.
#[test]
fn symbols_cover_the_outline_index() {
    use daedalus_lang::index::{SymbolKind, outline};
    use daedalus_lang::syntax::Syntax;
    let _g = all_languages();
    let samples: [(Language, &str); 9] = [
        (Language::Rust, RUST),
        (Language::Python, PYTHON),
        (Language::JavaScript, JS),
        (
            Language::Kotlin,
            "class ThreadSolver(val n: Int) {\n    fun solve(): Int = n\n}\nobject Registry\ntypealias Grid = List<Int>\nfun main() {}\n",
        ),
        (
            Language::TypeScript,
            "interface Cell { x: number }\nclass Maze { solve() {} }\ntype Id = string;\nenum Dir { N, S }\nfunction go(): void {}\n",
        ),
        (
            Language::Java,
            "class Maze { Maze() {} int solve() { return 0; } }\ninterface Solver { void run(); }\nrecord Pt(int x) {}\n",
        ),
        (
            Language::Go,
            "package m\ntype Cell struct{}\ntype Walker interface{ Walk() }\nfunc (c Cell) Open() {}\nfunc main() {}\n",
        ),
        (
            Language::C,
            "struct cell { int x; };\nstruct cell c;\nstatic char *name(int n) { return 0; }\n",
        ),
        (
            Language::Cpp,
            "namespace a { class Maze { public: void solve() {} }; }\nint Maze::size() { return 1; }\n",
        ),
    ];
    for (lang, src) in samples {
        let mut buf = TextBuffer::from_text(src);
        let syn = Syntax::new(lang, &mut buf).expect("grammar");
        let old = outline(lang, &syn, buf.rope());
        let psi = parse(lang, src);
        let new = psi.symbols();
        assert!(!old.is_empty());
        for o in &old {
            let ok = new.iter().any(|s| {
                s.name == o.name
                    && match o.kind {
                        SymbolKind::Class => s.kind.is_type() || s.kind == PsiKind::Module,
                        SymbolKind::Function => s.kind.is_callable(),
                    }
            });
            assert!(
                ok,
                "{lang:?}: {o:?} missing from {:?}\n{}",
                syms(&psi),
                psi.dump()
            );
        }
        // No phantom types: a bodyless `struct x` mentions, not declares.
        let types = new.iter().filter(|s| s.kind.is_type()).count();
        let old_types = old.iter().filter(|o| o.kind == SymbolKind::Class).count();
        assert!(types <= old_types, "{lang:?}: {:?}", syms(&psi));
    }
}
