//! Alt+Enter intentions: small, local rewrites offered at the caret, worked
//! out from the tree-sitter tree alone (no language server, nothing outside
//! the file). Each one is a pure function from the nodes around the caret to
//! text edits; [`available`] runs them all and is cheap enough for a key
//! press.
//!
//! The first ten:
//!
//! | id | example | languages |
//! |---|---|---|
//! | `flip-comparison` | `a < b` → `b > a` | any with binary expressions |
//! | `negate-comparison` | `a == b` → `a != b` | same |
//! | `toggle-boolean` | `true` ↔ `false` | same, Python `True`/`False` |
//! | `expand-compound-assignment` | `a += b` → `a = a + b` | same |
//! | `to-compound-assignment` | `a = a + b` → `a += b` | same |
//! | `remove-parentheses` | `(x)` → `x` around a simple operand | same |
//! | `swap-quotes` | `'hi'` ↔ `"hi"` | JavaScript, TypeScript, Python |
//! | `var-to-let` | `var x` → `let x` | JavaScript, TypeScript |
//! | `unwrap-to-expect` | `.unwrap()` → `.expect("…")` | Rust |
//! | `derive-debug` | add `Debug` to `#[derive]` | Rust |

use std::ops::Range;

use daedalus_lang::language::Language;
use ropey::Rope;
use tree_sitter::{Node, Tree};

/// One offered rewrite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Intention {
    pub id: &'static str,
    pub title: String,
    /// Non-overlapping char ranges of the file and their new text.
    pub edits: Vec<(Range<usize>, String)>,
    /// What to select afterwards (chars, in the edited text), e.g. the
    /// message of a new `expect("…")`.
    pub select: Option<Range<usize>>,
}

/// What an intention sees.
pub struct Context<'a> {
    pub language: Language,
    pub tree: &'a Tree,
    pub rope: &'a Rope,
    /// Caret (char index).
    pub cursor: usize,
}

impl Context<'_> {
    fn text(&self, n: Node) -> String {
        self.rope
            .byte_slice(n.start_byte()..n.end_byte())
            .to_string()
    }

    fn chars(&self, n: Node) -> Range<usize> {
        self.rope.byte_to_char(n.start_byte())..self.rope.byte_to_char(n.end_byte())
    }
}

type Finder = fn(&Context<'_>, Node<'_>) -> Option<Intention>;

const ALL: &[Finder] = &[
    flip_comparison,
    negate_comparison,
    toggle_boolean,
    expand_compound,
    to_compound,
    remove_parentheses,
    swap_quotes,
    var_to_let,
    unwrap_to_expect,
    derive_debug,
];

/// How far up from the caret's node intentions look.
const DEPTH: usize = 6;

/// Every intention that applies at the caret, nearest first, one per id.
pub fn available(ctx: &Context<'_>) -> Vec<Intention> {
    let byte = ctx.rope.char_to_byte(ctx.cursor.min(ctx.rope.len_chars()));
    let mut out: Vec<Intention> = Vec::new();
    // The node at the caret, or just before it (a caret right after `x`).
    let mut starts = vec![ctx.tree.root_node().descendant_for_byte_range(byte, byte)];
    if byte > 0 {
        starts.push(
            ctx.tree
                .root_node()
                .descendant_for_byte_range(byte - 1, byte - 1),
        );
    }
    for start in starts.into_iter().flatten() {
        let mut node = Some(start);
        for _ in 0..DEPTH {
            let Some(n) = node else { break };
            for find in ALL {
                if let Some(i) = find(ctx, n)
                    && !out.iter().any(|o| o.id == i.id)
                {
                    out.push(i);
                }
            }
            node = n.parent();
        }
    }
    out
}

/// Apply an intention's edits to `text` (for tests and previews).
pub fn apply(text: &str, i: &Intention) -> String {
    let mut rope = Rope::from_str(text);
    let mut edits = i.edits.clone();
    edits.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    for (r, new) in edits {
        rope.remove(r.clone());
        rope.insert(r.start, &new);
    }
    rope.to_string()
}

// ---- Binary expressions -----------------------------------------------------

const BINARY: &[&str] = &[
    "binary_expression",
    "binary_operator",
    "comparison_operator",
];

/// (left, operator, right) of a three-part binary expression.
fn binary<'t>(n: Node<'t>) -> Option<(Node<'t>, Node<'t>, Node<'t>)> {
    if !BINARY.contains(&n.kind()) || n.child_count() != 3 {
        return None;
    }
    Some((n.child(0)?, n.child(1)?, n.child(2)?))
}

fn flip_comparison(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    let (l, op, r) = binary(n)?;
    let flipped = match op.kind() {
        o @ ("==" | "!=" | "===" | "!==") => o,
        "<" => ">",
        ">" => "<",
        "<=" => ">=",
        ">=" => "<=",
        _ => return None,
    };
    let edits = vec![
        (ctx.chars(l), ctx.text(r)),
        (ctx.chars(op), flipped.to_owned()),
        (ctx.chars(r), ctx.text(l)),
    ];
    Some(Intention {
        id: "flip-comparison",
        title: format!("Flip '{}' (swap the operands)", op.kind()),
        edits,
        select: None,
    })
}

fn negate_comparison(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    let (_, op, _) = binary(n)?;
    let negated = match op.kind() {
        "==" => "!=",
        "!=" => "==",
        "===" => "!==",
        "!==" => "===",
        "<" => ">=",
        ">=" => "<",
        ">" => "<=",
        "<=" => ">",
        _ => return None,
    };
    Some(Intention {
        id: "negate-comparison",
        title: format!("Negate '{}' to '{negated}'", op.kind()),
        edits: vec![(ctx.chars(op), negated.to_owned())],
        select: None,
    })
}

// ---- Literals ---------------------------------------------------------------

fn toggle_boolean(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if n.named_child_count() > 0 {
        return None;
    }
    let text = ctx.text(n);
    let other = match text.as_str() {
        "true" => "false",
        "false" => "true",
        "True" if ctx.language == Language::Python => "False",
        "False" if ctx.language == Language::Python => "True",
        _ => return None,
    };
    let kind_ok = matches!(n.kind(), "true" | "false" | "boolean_literal" | "boolean")
        || n.parent().is_some_and(|p| p.kind() == "boolean_literal");
    if !kind_ok {
        return None;
    }
    Some(Intention {
        id: "toggle-boolean",
        title: format!("Change to {other}"),
        edits: vec![(ctx.chars(n), other.to_owned())],
        select: None,
    })
}

/// A string literal's quote and body, if it is a simple one-line string
/// with only an optional letter prefix (`f`, `r`, `b`).
fn simple_string(text: &str) -> Option<(&str, char, &str)> {
    let prefix_len = text.find(['\'', '"'])?;
    let (prefix, rest) = text.split_at(prefix_len);
    if !prefix.chars().all(|c| c.is_ascii_alphabetic()) || prefix.len() > 2 {
        return None;
    }
    let q = rest.chars().next()?;
    let body = rest.strip_prefix(q)?.strip_suffix(q)?;
    if rest.len() < 2 || body.starts_with(q) || body.contains('\n') {
        return None;
    }
    Some((prefix, q, body))
}

fn swap_quotes(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if !matches!(
        ctx.language,
        Language::JavaScript | Language::TypeScript | Language::Python
    ) || n.kind() != "string"
    {
        return None;
    }
    let text = ctx.text(n);
    let (prefix, q, body) = simple_string(&text)?;
    let other = if q == '"' { '\'' } else { '"' };
    // Quotes inside would need escaping changes: leave those alone.
    if body.contains(other) || body.contains('\\') {
        return None;
    }
    Some(Intention {
        id: "swap-quotes",
        title: if other == '"' {
            "Use double quotes".into()
        } else {
            "Use single quotes".into()
        },
        edits: vec![(ctx.chars(n), format!("{prefix}{other}{body}{other}"))],
        select: None,
    })
}

// ---- Assignments ------------------------------------------------------------

const ASSIGN: &[&str] = &[
    "compound_assignment_expr",
    "augmented_assignment_expression",
    "augmented_assignment",
    "assignment_expression",
    "assignment",
    "assignment_statement",
];

/// Operands that need no parentheses after an operator.
fn is_simple(n: Node<'_>) -> bool {
    matches!(
        n.kind(),
        "identifier"
            | "integer_literal"
            | "float_literal"
            | "integer"
            | "float"
            | "number"
            | "string"
            | "string_literal"
            | "field_expression"
            | "member_expression"
            | "attribute"
            | "call_expression"
            | "call"
            | "parenthesized_expression"
            | "true"
            | "false"
            | "boolean_literal"
    )
}

fn expand_compound(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if !ASSIGN.contains(&n.kind()) || n.child_count() != 3 {
        return None;
    }
    let (l, op, r) = (n.child(0)?, n.child(1)?, n.child(2)?);
    let base = op.kind().strip_suffix('=')?;
    if base.is_empty() || matches!(base, "=" | "!" | "<" | ">" | ":") {
        return None;
    }
    let right = if is_simple(r) {
        ctx.text(r)
    } else {
        format!("({})", ctx.text(r))
    };
    let left = ctx.text(l);
    Some(Intention {
        id: "expand-compound-assignment",
        title: format!("Expand '{}' to '{left} = {left} {base} …'", op.kind()),
        edits: vec![(
            ctx.chars(op).start..ctx.chars(r).end,
            format!("= {left} {base} {right}"),
        )],
        select: None,
    })
}

fn to_compound(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if !ASSIGN.contains(&n.kind()) || n.child_count() != 3 {
        return None;
    }
    let (l, eq, r) = (n.child(0)?, n.child(1)?, n.child(2)?);
    if eq.kind() != "=" {
        return None;
    }
    let (bl, bop, br) = binary(r)?;
    if !matches!(
        bop.kind(),
        "+" | "-" | "*" | "/" | "%" | "<<" | ">>" | "&" | "|" | "^"
    ) || ctx.text(bl) != ctx.text(l)
    {
        return None;
    }
    let op = format!("{}=", bop.kind());
    Some(Intention {
        id: "to-compound-assignment",
        title: format!("Replace with '{op}'"),
        edits: vec![(
            ctx.chars(eq).start..ctx.chars(br).end,
            format!("{op} {}", ctx.text(br)),
        )],
        select: None,
    })
}

// ---- Parentheses ------------------------------------------------------------

fn remove_parentheses(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if n.kind() != "parenthesized_expression" || n.named_child_count() != 1 {
        return None;
    }
    let inner = n.named_child(0)?;
    let parent = n.parent()?;
    // `if (x)` in C-like languages needs its parentheses.
    let needs = parent.kind().ends_with("_statement") || parent.kind().ends_with("_clause");
    let simple = matches!(
        inner.kind(),
        "identifier"
            | "integer_literal"
            | "float_literal"
            | "integer"
            | "float"
            | "number"
            | "string"
            | "string_literal"
            | "field_expression"
            | "member_expression"
            | "attribute"
            | "call_expression"
            | "call"
            | "parenthesized_expression"
            | "true"
            | "false"
            | "boolean_literal"
    );
    if !simple || (needs && ctx.language != Language::Rust && ctx.language != Language::Python) {
        return None;
    }
    Some(Intention {
        id: "remove-parentheses",
        title: "Remove redundant parentheses".into(),
        edits: vec![(ctx.chars(n), ctx.text(inner))],
        select: None,
    })
}

// ---- JavaScript / TypeScript --------------------------------------------------

fn var_to_let(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if !matches!(ctx.language, Language::JavaScript | Language::TypeScript)
        || n.kind() != "variable_declaration"
    {
        return None;
    }
    let kw = n.child(0)?;
    (kw.kind() == "var").then(|| Intention {
        id: "var-to-let",
        title: "Replace 'var' with 'let'".into(),
        edits: vec![(ctx.chars(kw), "let".into())],
        select: None,
    })
}

// ---- Rust ---------------------------------------------------------------------

fn unwrap_to_expect(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if ctx.language != Language::Rust || n.kind() != "call_expression" {
        return None;
    }
    let f = n.child_by_field_name("function")?;
    let args = n.child_by_field_name("arguments")?;
    if f.kind() != "field_expression" || args.named_child_count() != 0 {
        return None;
    }
    let field = f.child_by_field_name("field")?;
    if ctx.text(field) != "unwrap" {
        return None;
    }
    let range = ctx.chars(field).start..ctx.chars(args).end;
    const MSG: &str = "why this cannot fail";
    let start = range.start + "expect(\"".chars().count();
    Some(Intention {
        id: "unwrap-to-expect",
        title: "Replace .unwrap() with .expect(\"…\")".into(),
        edits: vec![(range, format!("expect(\"{MSG}\")"))],
        select: Some(start..start + MSG.chars().count()),
    })
}

fn derive_debug(ctx: &Context<'_>, n: Node<'_>) -> Option<Intention> {
    if ctx.language != Language::Rust || !matches!(n.kind(), "struct_item" | "enum_item") {
        return None;
    }
    // Attributes are the item's preceding siblings.
    let mut prev = n.prev_sibling();
    while let Some(p) = prev {
        if p.kind() != "attribute_item" {
            break;
        }
        let text = ctx.text(p);
        if let Some(open) = text.find("derive(") {
            let list = &text[open + "derive(".len()..];
            let names: Vec<&str> = list.split([',', ')']).map(str::trim).collect();
            if names.contains(&"Debug") {
                return None;
            }
            // Insert `Debug, ` first in the list.
            let at = ctx.chars(p).start + text[..open + "derive(".len()].chars().count();
            return Some(Intention {
                id: "derive-debug",
                title: "Add Debug to #[derive]".into(),
                edits: vec![(at..at, "Debug, ".into())],
                select: None,
            });
        }
        prev = p.prev_sibling();
    }
    let start = ctx.chars(n).start;
    let line = ctx.rope.char_to_line(start);
    let line_start = ctx.rope.line_to_char(line);
    let indent: String = ctx
        .rope
        .slice(line_start..start)
        .chars()
        .take_while(|c| c.is_whitespace())
        .collect();
    Some(Intention {
        id: "derive-debug",
        title: "Add #[derive(Debug)]".into(),
        edits: vec![(start..start, format!("#[derive(Debug)]\n{indent}"))],
        select: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use daedalus_lang::buffer::TextBuffer;
    use daedalus_lang::syntax::Syntax;

    /// Intentions at the first `|` of `src` (removed).
    fn at(lang: Language, src: &str) -> (String, Vec<Intention>) {
        let cursor_b = src.find('|').expect("a caret mark");
        let text = src.replacen('|', "", 1);
        let mut buf = TextBuffer::from_text(&text);
        let syn = Syntax::new(lang, &mut buf).expect("grammar");
        let rope = Rope::from_str(&text);
        let ctx = Context {
            language: lang,
            tree: syn.tree().unwrap(),
            rope: &rope,
            cursor: rope.byte_to_char(cursor_b),
        };
        (text, available(&ctx))
    }

    fn run(lang: Language, src: &str, id: &str) -> String {
        let (text, found) = at(lang, src);
        let i = found.iter().find(|i| i.id == id).unwrap_or_else(|| {
            panic!(
                "{id} not offered in {src:?}: {:?}",
                found.iter().map(|i| i.id).collect::<Vec<_>>()
            )
        });
        apply(&text, i)
    }

    fn ids(lang: Language, src: &str) -> Vec<&'static str> {
        at(lang, src).1.iter().map(|i| i.id).collect()
    }

    #[test]
    fn comparisons() {
        let r = Language::Rust;
        assert_eq!(
            run(r, "fn f() { if a |< b {} }", "flip-comparison"),
            "fn f() { if b > a {} }"
        );
        assert_eq!(
            run(r, "fn f() { x |== y; }", "negate-comparison"),
            "fn f() { x != y; }"
        );
        let js = Language::JavaScript;
        assert_eq!(
            run(js, "if (a |=== b) {}", "flip-comparison"),
            "if (b === a) {}"
        );
        assert_eq!(
            run(js, "if (a |>= b) {}", "negate-comparison"),
            "if (a < b) {}"
        );
        let py = Language::Python;
        assert_eq!(
            run(py, "ok = a |<= b\n", "flip-comparison"),
            "ok = b >= a\n"
        );
        // Not a comparison.
        assert!(!ids(r, "fn f() { a |- b; }").contains(&"flip-comparison"));
    }

    #[test]
    fn booleans() {
        assert_eq!(
            run(Language::Rust, "const A: bool = tr|ue;", "toggle-boolean"),
            "const A: bool = false;"
        );
        assert_eq!(
            run(Language::JavaScript, "let a = |false;", "toggle-boolean"),
            "let a = true;"
        );
        assert_eq!(
            run(Language::Python, "a = Tr|ue\n", "toggle-boolean"),
            "a = False\n"
        );
    }

    #[test]
    fn compound_assignments() {
        let r = Language::Rust;
        assert_eq!(
            run(
                r,
                "fn f() { total |+= 2 * x; }",
                "expand-compound-assignment"
            ),
            "fn f() { total = total + (2 * x); }"
        );
        assert_eq!(
            run(r, "fn f() { n |-= 1; }", "expand-compound-assignment"),
            "fn f() { n = n - 1; }"
        );
        assert_eq!(
            run(r, "fn f() { n |= n * k; }", "to-compound-assignment"),
            "fn f() { n *= k; }"
        );
        assert_eq!(
            run(
                Language::JavaScript,
                "s |= s + t;",
                "to-compound-assignment"
            ),
            "s += t;"
        );
        assert_eq!(
            run(Language::Python, "n |+= 1\n", "expand-compound-assignment"),
            "n = n + 1\n"
        );
        assert!(!ids(r, "fn f() { n |= m * k; }").contains(&"to-compound-assignment"));
    }

    #[test]
    fn parentheses() {
        assert_eq!(
            run(
                Language::Rust,
                "fn f() { let a = (|x); }",
                "remove-parentheses"
            ),
            "fn f() { let a = x; }"
        );
        // C-like `if (x)` keeps them.
        assert!(!ids(Language::JavaScript, "if (|x) {}").contains(&"remove-parentheses"));
        // Not around a compound expression.
        assert!(
            !ids(Language::Rust, "fn f() { let a = (|x + 1) * 2; }")
                .contains(&"remove-parentheses")
        );
    }

    #[test]
    fn quotes_and_var() {
        assert_eq!(
            run(Language::JavaScript, "let s = 'h|i';", "swap-quotes"),
            "let s = \"hi\";"
        );
        assert_eq!(
            run(Language::Python, "s = f\"{|x}\"\n", "swap-quotes"),
            "s = f'{x}'\n"
        );
        assert!(!ids(Language::JavaScript, "let s = 'it\"|s';").contains(&"swap-quotes"));
        assert_eq!(
            run(Language::TypeScript, "v|ar n = 1;", "var-to-let"),
            "let n = 1;"
        );
    }

    #[test]
    fn rust_specific() {
        let r = Language::Rust;
        let (text, found) = at(r, "fn f() { let v = open().un|wrap(); }");
        let i = found.iter().find(|i| i.id == "unwrap-to-expect").unwrap();
        let out = apply(&text, i);
        assert_eq!(
            out,
            "fn f() { let v = open().expect(\"why this cannot fail\"); }"
        );
        let sel = i.select.clone().unwrap();
        assert_eq!(
            Rope::from_str(&out).slice(sel).to_string(),
            "why this cannot fail"
        );

        assert_eq!(
            run(r, "struct |Point { x: i32 }", "derive-debug"),
            "#[derive(Debug)]\nstruct Point { x: i32 }"
        );
        assert_eq!(
            run(
                r,
                "mod m {\n    #[derive(Clone)]\n    enum |E { A }\n}",
                "derive-debug"
            ),
            "mod m {\n    #[derive(Debug, Clone)]\n    enum E { A }\n}"
        );
        assert!(!ids(r, "#[derive(Debug)]\nstruct |P;").contains(&"derive-debug"));
    }

    #[test]
    fn ten_intentions() {
        assert_eq!(ALL.len(), 10);
    }
}
