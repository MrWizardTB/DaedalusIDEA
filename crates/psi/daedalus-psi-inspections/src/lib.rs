//! # daedalus-psi-inspections
//!
//! Code inspections on a [`PsiFile`]: each [`Inspection`] reports
//! [`Problem`]s (a byte range, a message, a severity) with optional
//! [`QuickFix`]es (text edits, applied as one undo step by the editor's
//! Alt+Enter). Pure functions of the PSI and the text: no I/O, no state,
//! safe to run on a worker thread.
//!
//! | id | finds | severity | quick fix |
//! |---|---|---|---|
//! | `unused-variable` | a local never read | warning | remove it (initializer without calls) |
//! | `unused-parameter` | a parameter never read | info | — |
//! | `unreachable-code` | statements after `return` / `break` / `continue` / `throw` / `raise` | warning | remove them |
//! | `empty-block` | an empty `catch` / `except` (warning), an empty `if` / loop body (info) | | — |
//! | `duplicate-import` | the same import twice | warning | remove the duplicate |
//! | `shadowed-variable` | a local hiding one of an enclosing block | info | — |
//! | `sql-concatenation` | SQL built from a string plus a value (`+`, `.`, `${}`, f-strings, `"$id"`) | warning | — |
//!
//! Limits: resolution is by scope and name (`daedalus-psi-resolve`), so a
//! variable read only through a macro or `eval` looks unused; unused
//! parameters are only infos, since callbacks and trait methods must keep
//! their signature.

use std::collections::HashMap;

use daedalus_lang::Language;
use daedalus_psi_core::{PsiElement, PsiFile, PsiKind, PsiScope, TextRange};

/// How bad a problem is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A safe rewrite for a problem: byte-range edits of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuickFix {
    pub title: String,
    /// Non-overlapping byte ranges and their new text.
    pub edits: Vec<(TextRange, String)>,
}

/// One finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    pub inspection: &'static str,
    pub severity: Severity,
    /// Bytes of the file the problem is about.
    pub range: TextRange,
    pub message: String,
    pub fixes: Vec<QuickFix>,
}

/// One inspection.
pub trait Inspection: Sync {
    /// Stable id (`unused-variable`).
    fn id(&self) -> &'static str;
    /// Short human title.
    fn title(&self) -> &'static str;
    /// Default severity (some report a lower one for milder cases).
    fn severity(&self) -> Severity;
    fn check(&self, file: &PsiFile, text: &str) -> Vec<Problem>;
}

/// Every built-in inspection.
pub fn all() -> &'static [&'static dyn Inspection] {
    &[
        &UnusedVariable,
        &UnusedParameter,
        &Unreachable,
        &EmptyBlock,
        &DuplicateImport,
        &Shadowed,
        &SqlConcatenation,
    ]
}

/// Files larger than this are not inspected (the per-name usage search
/// is quadratic in the worst case).
pub const MAX_BYTES: usize = 512 * 1024;

/// Run every inspection; problems sorted by position.
pub fn run(file: &PsiFile, text: &str) -> Vec<Problem> {
    if text.len() > MAX_BYTES || file.language() == Language::PlainText.display_name() {
        return Vec::new();
    }
    let mut out: Vec<Problem> = all().iter().flat_map(|i| i.check(file, text)).collect();
    out.sort_by_key(|p| (p.range.start, p.severity));
    out
}

/// Problems whose range touches byte `offset` (the caret), with fixes.
pub fn fixes_at(problems: &[Problem], offset: u32) -> Vec<(&Problem, &QuickFix)> {
    problems
        .iter()
        .filter(|p| p.range.contains_inclusive(offset))
        .flat_map(|p| p.fixes.iter().map(move |f| (p, f)))
        .collect()
}

/// Apply byte edits to `text` (tests, previews).
pub fn apply_edits(text: &str, edits: &[(TextRange, String)]) -> String {
    let mut edits = edits.to_vec();
    edits.sort_by_key(|(r, _)| std::cmp::Reverse(r.start));
    let mut s = text.to_owned();
    for (r, new) in edits {
        s.replace_range(r.as_range(), &new);
    }
    s
}

fn language_of(file: &PsiFile) -> Language {
    Language::every()
        .find(|l| l.display_name() == file.language())
        .unwrap_or(Language::PlainText)
}

// ---- shared helpers -------------------------------------------------------

fn is_callable_or_scope_owner(file: &PsiFile, e: PsiElement) -> bool {
    file.kind(e).is_callable()
}

/// The callable a binding lives in, if any.
fn enclosing_callable(file: &PsiFile, e: PsiElement) -> Option<PsiElement> {
    file.ancestors(e)
        .find(|a| is_callable_or_scope_owner(file, *a))
}

/// Statement-list elements: blocks and Go's `statement_list`.
fn is_statement_list(file: &PsiFile, e: PsiElement) -> bool {
    file.kind(e) == PsiKind::Block || file.raw_kind(e) == "statement_list"
}

/// The statement holding `e`: its highest ancestor below a block.
fn statement_of(file: &PsiFile, e: PsiElement) -> PsiElement {
    let mut s = e;
    while let Some(p) = file.parent(s) {
        if is_statement_list(file, p) || file.kind(p) == PsiKind::File {
            break;
        }
        s = p;
    }
    s
}

/// `range` widened to whole lines when only whitespace shares them
/// (removing a statement then removes its line).
fn whole_lines(text: &str, r: TextRange) -> TextRange {
    let (a, z) = (r.start as usize, r.end as usize);
    let line_start = text[..a].rfind('\n').map_or(0, |i| i + 1);
    let line_end = text[z..].find('\n').map_or(text.len(), |i| z + i + 1);
    let before_blank = text[line_start..a].trim().is_empty();
    let after_blank = text[z..line_end].trim().is_empty();
    if before_blank && after_blank {
        TextRange::new(line_start as u32, line_end as u32)
    } else {
        r
    }
}

/// Non-binding identifiers by name (reads, calls, …).
fn reads_by_name(file: &PsiFile) -> HashMap<&str, Vec<PsiElement>> {
    let mut m: HashMap<&str, Vec<PsiElement>> = HashMap::new();
    for e in file.elements() {
        if file.kind(e) == PsiKind::Identifier
            && !file.is_binding(e)
            && let Some(n) = file.name(e)
        {
            m.entry(n).or_default().push(e);
        }
    }
    m
}

/// Whether binding `b` is read: some same-named identifier inside its
/// scope resolves to it (Python: to any binding of the name in the same
/// function, since `x = 1` then `x += 1` rebinds).
fn is_read(file: &PsiFile, reads: &HashMap<&str, Vec<PsiElement>>, b: PsiElement) -> bool {
    let Some(name) = file.name(b) else {
        return true;
    };
    let scope = file.binding_scope(b).unwrap_or(PsiElement::ROOT);
    let python = file.language() == Language::Python.display_name();
    // Rust inline format arguments (`println!("{name}")`, `{name:?}`) and
    // the like: a string in the scope naming it in braces.
    let in_format = || {
        let (a, b) = (format!("{{{name}}}"), format!("{{{name}:"));
        file.descendants(scope).any(|s| {
            file.kind(s) == PsiKind::StringLiteral && {
                let t = file.text_of(s);
                t.contains(&a) || t.contains(&b)
            }
        })
    };
    let Some(cands) = reads.get(name) else {
        return in_format();
    };
    let read = cands.iter().any(|c| {
        if !file.is_within(*c, scope) {
            return false;
        }
        match daedalus_psi_resolve::resolve_local(file, *c) {
            Some(t) if t == b => true,
            Some(t) => python && file.binding_scope(t) == Some(scope),
            // Unresolved (a member access, a macro body): be safe.
            None => file.parent(*c).is_some_and(|p| {
                file.raw_kind(p).contains("macro") || file.raw_kind(p) == "token_tree"
            }),
        }
    });
    read || in_format()
}

/// Python `global x` / `nonlocal x` in the function: assigning `x` there
/// changes state outside it.
fn declared_global(file: &PsiFile, func: PsiElement, name: &str) -> bool {
    file.descendants(func).any(|d| {
        matches!(file.raw_kind(d), "global_statement" | "nonlocal_statement")
            && file
                .descendants(d)
                .any(|i| file.kind(i) == PsiKind::Identifier && file.name(i) == Some(name))
    })
}

fn ignored_name(name: &str) -> bool {
    name.starts_with('_') || matches!(name, "self" | "this" | "cls" | "super")
}

/// The binding's declaring element: Variable or Parameter (or `None`).
fn declaring(file: &PsiFile, b: PsiElement) -> Option<(PsiElement, PsiKind)> {
    for a in file.ancestors(b).take(4) {
        let k = file.kind(a);
        if matches!(k, PsiKind::Variable | PsiKind::Parameter) {
            return Some((a, k));
        }
        if file.raw_kind(a).contains("parameter") {
            return Some((a, PsiKind::Parameter));
        }
        if is_statement_list(file, a) || k.is_callable() {
            break;
        }
    }
    None
}

// ---- unused variable ------------------------------------------------------

struct UnusedVariable;

/// Whether `e` has no calls, `new`, `await`, `yield` or assignments inside
/// (removing it cannot drop a side effect).
fn side_effect_free(file: &PsiFile, e: PsiElement) -> bool {
    !file.descendants(e).any(|d| {
        let k = file.raw_kind(d);
        file.kind(d) == PsiKind::Call
            || k.contains("await")
            || k.contains("yield")
            || k.contains("assignment")
            || k.contains("update_expression")
            || k.contains("macro")
    })
}

impl Inspection for UnusedVariable {
    fn id(&self) -> &'static str {
        "unused-variable"
    }
    fn title(&self) -> &'static str {
        "Unused local variable"
    }
    fn severity(&self) -> Severity {
        Severity::Warning
    }
    fn check(&self, file: &PsiFile, text: &str) -> Vec<Problem> {
        let reads = reads_by_name(file);
        let mut out = Vec::new();
        for b in file.elements() {
            if !file.is_binding(b) || enclosing_callable(file, b).is_none() {
                continue;
            }
            let Some(name) = file.name(b) else { continue };
            if ignored_name(name) {
                continue;
            }
            let Some((decl, PsiKind::Variable)) = declaring(file, b) else {
                continue;
            };
            // Fields and class attributes are not locals.
            if file
                .ancestors(b)
                .take_while(|a| !file.kind(*a).is_callable())
                .any(|a| file.kind(a).is_container())
            {
                continue;
            }
            if is_read(file, &reads, b) {
                continue;
            }
            let mut fixes = Vec::new();
            let bindings = file
                .descendants(decl)
                .filter(|d| file.is_binding(*d))
                .count();
            let stmt = statement_of(file, decl);
            let single = file
                .descendants(stmt)
                .chain([stmt])
                .filter(|d| file.kind(*d) == PsiKind::Variable)
                .count()
                == 1;
            let global =
                enclosing_callable(file, b).is_some_and(|f| declared_global(file, f, name));
            if global {
                continue;
            }
            if bindings == 1 && single && side_effect_free(file, stmt) {
                fixes.push(QuickFix {
                    title: format!("Remove unused variable '{name}'"),
                    edits: vec![(whole_lines(text, file.range(stmt)), String::new())],
                });
            }
            out.push(Problem {
                inspection: self.id(),
                severity: self.severity(),
                range: file.range(b),
                message: format!("Variable '{name}' is never used"),
                fixes,
            });
        }
        out
    }
}

// ---- unused parameter -----------------------------------------------------

struct UnusedParameter;

impl Inspection for UnusedParameter {
    fn id(&self) -> &'static str {
        "unused-parameter"
    }
    fn title(&self) -> &'static str {
        "Unused parameter"
    }
    fn severity(&self) -> Severity {
        Severity::Info
    }
    fn check(&self, file: &PsiFile, _text: &str) -> Vec<Problem> {
        let reads = reads_by_name(file);
        let mut out = Vec::new();
        for b in file.elements() {
            if !file.is_binding(b) {
                continue;
            }
            let Some(name) = file.name(b) else { continue };
            if ignored_name(name) {
                continue;
            }
            if !matches!(declaring(file, b), Some((_, PsiKind::Parameter))) {
                continue;
            }
            let Some(func) = enclosing_callable(file, b) else {
                continue;
            };
            // No body (a trait or interface method), or a trait impl
            // whose signature is fixed.
            if !file.children(func).any(|c| file.kind(c) == PsiKind::Block) {
                continue;
            }
            if file.ancestors(func).any(|a| {
                file.kind(a) == PsiKind::Impl
                    && file
                        .text_of(a)
                        .split('{')
                        .next()
                        .is_some_and(|h| h.contains(" for "))
            }) {
                continue;
            }
            if is_read(file, &reads, b) {
                continue;
            }
            out.push(Problem {
                inspection: self.id(),
                severity: self.severity(),
                range: file.range(b),
                message: format!("Parameter '{name}' is never used"),
                fixes: Vec::new(),
            });
        }
        out
    }
}

// ---- unreachable code -----------------------------------------------------

struct Unreachable;

fn terminates(file: &PsiFile, stmt: PsiElement) -> bool {
    let jump = |k: &str| {
        matches!(
            k,
            "return_statement"
                | "break_statement"
                | "continue_statement"
                | "throw_statement"
                | "raise_statement"
                | "return_expression"
                | "break_expression"
                | "continue_expression"
        )
    };
    if jump(file.raw_kind(stmt)) {
        return true;
    }
    // Rust: `return x;` is an expression statement.
    file.raw_kind(stmt) == "expression_statement"
        && file
            .first_child(stmt)
            .is_some_and(|c| jump(file.raw_kind(c)))
}

impl Inspection for Unreachable {
    fn id(&self) -> &'static str {
        "unreachable-code"
    }
    fn title(&self) -> &'static str {
        "Unreachable code"
    }
    fn severity(&self) -> Severity {
        Severity::Warning
    }
    fn check(&self, file: &PsiFile, text: &str) -> Vec<Problem> {
        let mut out = Vec::new();
        for list in file.elements().filter(|e| is_statement_list(file, *e)) {
            let stmts: Vec<PsiElement> = file
                .children(list)
                .filter(|c| file.kind(*c) != PsiKind::Comment)
                .collect();
            let Some(i) = stmts.iter().position(|s| terminates(file, *s)) else {
                continue;
            };
            // Declarations after a return are hoisted (JS functions, nested
            // Rust items): not dead.
            let dead: Vec<PsiElement> = stmts[i + 1..]
                .iter()
                .copied()
                .filter(|s| {
                    let k = file.kind(*s);
                    !(k.is_declaration() && k != PsiKind::Variable)
                })
                .collect();
            let (Some(first), Some(last)) = (dead.first(), dead.last()) else {
                continue;
            };
            let r = file.range(*first).cover(file.range(*last));
            // Only when nothing hoisted sits between them.
            let contiguous = dead.len() == stmts.len() - i - 1;
            out.push(Problem {
                inspection: self.id(),
                severity: self.severity(),
                range: r,
                message: "Unreachable code".into(),
                fixes: if contiguous {
                    let line = whole_lines(text, r);
                    vec![QuickFix {
                        title: "Remove unreachable code".into(),
                        edits: vec![(line, String::new())],
                    }]
                } else {
                    Vec::new()
                },
            });
        }
        out
    }
}

// ---- empty blocks ---------------------------------------------------------

struct EmptyBlock;

fn is_empty_block(file: &PsiFile, b: PsiElement) -> bool {
    file.children(b)
        .all(|c| file.kind(c) == PsiKind::Comment || file.raw_kind(c) == "pass_statement")
        && !file.children(b).any(|c| file.kind(c) == PsiKind::Comment)
}

impl Inspection for EmptyBlock {
    fn id(&self) -> &'static str {
        "empty-block"
    }
    fn title(&self) -> &'static str {
        "Empty block"
    }
    fn severity(&self) -> Severity {
        Severity::Warning
    }
    fn check(&self, file: &PsiFile, _text: &str) -> Vec<Problem> {
        let mut out = Vec::new();
        for b in file.elements().filter(|e| file.kind(*e) == PsiKind::Block) {
            let Some(p) = file.parent(b) else { continue };
            let pk = file.raw_kind(p);
            let (severity, what) =
                if pk.contains("catch") || pk.contains("except") || pk.contains("rescue") {
                    (
                        Severity::Warning,
                        "Empty catch block: the error is silently ignored",
                    )
                } else if pk.starts_with("if")
                    || pk.contains("else")
                    || pk.starts_with("while")
                    || pk.starts_with("for")
                {
                    (Severity::Info, "Empty block")
                } else {
                    continue;
                };
            if !is_empty_block(file, b) {
                continue;
            }
            out.push(Problem {
                inspection: self.id(),
                severity,
                range: file.range(b),
                message: what.into(),
                fixes: Vec::new(),
            });
        }
        out
    }
}

// ---- duplicate imports ----------------------------------------------------

struct DuplicateImport;

impl Inspection for DuplicateImport {
    fn id(&self) -> &'static str {
        "duplicate-import"
    }
    fn title(&self) -> &'static str {
        "Duplicate import"
    }
    fn severity(&self) -> Severity {
        Severity::Warning
    }
    fn check(&self, file: &PsiFile, text: &str) -> Vec<Problem> {
        // Per parent: the same `use super::*;` in two modules, or one
        // `import os` in two functions, are not duplicates.
        let mut seen: HashMap<(Option<PsiElement>, String), PsiElement> = HashMap::new();
        let mut out = Vec::new();
        for e in file.elements() {
            if file.kind(e) != PsiKind::Import
                || file.ancestors(e).any(|a| file.kind(a) == PsiKind::Import)
            {
                continue;
            }
            let key: String = file
                .text_of(e)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .trim_end_matches(';')
                .to_owned();
            let key = (file.parent(e), key);
            if let Some(first) = seen.get(&key) {
                let line = file.line_of(file.range(*first).start) + 1;
                out.push(Problem {
                    inspection: self.id(),
                    severity: self.severity(),
                    range: file.range(e),
                    message: format!("Duplicate import (already on line {line})"),
                    fixes: vec![QuickFix {
                        title: "Remove duplicate import".into(),
                        edits: vec![(whole_lines(text, file.range(e)), String::new())],
                    }],
                });
            } else {
                seen.insert(key, e);
            }
        }
        out
    }
}

// ---- shadowing ------------------------------------------------------------

struct Shadowed;

impl Inspection for Shadowed {
    fn id(&self) -> &'static str {
        "shadowed-variable"
    }
    fn title(&self) -> &'static str {
        "Variable shadows an outer one"
    }
    fn severity(&self) -> Severity {
        Severity::Info
    }
    fn check(&self, file: &PsiFile, _text: &str) -> Vec<Problem> {
        let mut out = Vec::new();
        // Python scopes are whole functions: a rebinding is not a shadow.
        if file.language() == Language::Python.display_name() {
            return out;
        }
        for b in file.elements() {
            if !file.is_binding(b) || !matches!(declaring(file, b), Some((_, PsiKind::Variable))) {
                continue;
            }
            let Some(name) = file.name(b) else { continue };
            if ignored_name(name) {
                continue;
            }
            let Some(func) = enclosing_callable(file, b) else {
                continue;
            };
            let Some(scope) = file.binding_scope(b) else {
                continue;
            };
            let at = file.range(b).start;
            let outer = PsiScope::new(file, scope)
                .chain()
                .skip(1)
                .take_while(|s| file.is_within(s.element(), func))
                .find_map(|s| s.lookup(name, at))
                .filter(|o| file.kind(*o) == PsiKind::Identifier && file.range(*o).start < at);
            if let Some(o) = outer {
                let line = file.line_of(file.range(o).start) + 1;
                out.push(Problem {
                    inspection: self.id(),
                    severity: self.severity(),
                    range: file.range(b),
                    message: format!("'{name}' shadows the variable declared on line {line}"),
                    fixes: Vec::new(),
                });
            }
        }
        out
    }
}

// ---- SQL built by concatenation -------------------------------------------

struct SqlConcatenation;

/// The literal's content as SQL would start: quotes and prefixes dropped.
fn literal_starts_sql(file: &PsiFile, e: PsiElement) -> bool {
    let t = file.text_of(e);
    let t = t
        .find(['"', '\'', '`'])
        .map_or(t, |i| &t[i..])
        .trim_start_matches(['"', '\'', '`']);
    daedalus_psi_inject::sql::looks_like_sql(t)
}

fn is_literal(file: &PsiFile, e: PsiElement) -> bool {
    let k = file.raw_kind(e);
    file.kind(e) == PsiKind::StringLiteral
        || k.contains("literal")
        || matches!(
            k,
            "integer" | "float" | "number" | "true" | "false" | "none" | "null"
        )
}

const MESSAGE: &str = "SQL built from strings and values: use query parameters (`?`, `$1`, `:name`) to avoid SQL injection";

impl Inspection for SqlConcatenation {
    fn id(&self) -> &'static str {
        "sql-concatenation"
    }
    fn title(&self) -> &'static str {
        "SQL built by string concatenation"
    }
    fn severity(&self) -> Severity {
        Severity::Warning
    }
    fn check(&self, file: &PsiFile, _text: &str) -> Vec<Problem> {
        let mut out: Vec<Problem> = Vec::new();
        let host = language_of(file);
        let push = |out: &mut Vec<Problem>, r: TextRange| {
            if !out
                .iter()
                .any(|p| p.range.contains_range(r) || r.contains_range(p.range))
            {
                out.push(Problem {
                    inspection: "sql-concatenation",
                    severity: Severity::Warning,
                    range: r,
                    message: MESSAGE.into(),
                    fixes: Vec::new(),
                });
            }
        };
        // `"SELECT … WHERE id = " + id` (`.` in PHP, `%` in Python).
        for e in file.elements() {
            let k = file.raw_kind(e);
            if !(k.contains("binary") || k == "concatenated_string") {
                continue;
            }
            let kids: Vec<PsiElement> = file.children(e).collect();
            if kids.len() < 2 {
                continue;
            }
            let op = file
                .slice(TextRange::new(
                    file.range(kids[0]).end,
                    file.range(kids[1]).start,
                ))
                .trim()
                .to_owned();
            if !matches!(op.as_str(), "+" | "." | "%" | "||") {
                continue;
            }
            let sql = kids
                .iter()
                .any(|c| file.kind(*c) == PsiKind::StringLiteral && literal_starts_sql(file, *c))
                || kids.first().is_some_and(|c| {
                    file.raw_kind(*c).contains("binary")
                        && file.descendants(*c).any(|d| {
                            file.kind(d) == PsiKind::StringLiteral && literal_starts_sql(file, d)
                        })
                });
            let value = kids
                .iter()
                .any(|c| !is_literal(file, *c) && !file.raw_kind(*c).contains("binary"));
            if sql && value {
                push(&mut out, file.range(e));
            }
        }
        // Interpolated SQL: f-strings, template literals, PHP "$id".
        for inj in daedalus_psi_inject::find_injections(file, host) {
            if inj.reason != daedalus_psi_inject::InjectionReason::Block
                && inj.language == daedalus_psi_inject::sql_language()
                && inj
                    .map
                    .segments()
                    .iter()
                    .any(|s| s.kind == daedalus_psi_inject::SegmentKind::Hole)
            {
                push(&mut out, file.range(inj.element));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
