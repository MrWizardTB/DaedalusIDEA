//! # daedalus-psi-resolve
//!
//! Name resolution on PSI:
//!
//! - [`goto_definition`]: the identifier at an offset → its declaration:
//!   parameters and locals by walking scopes ([`daedalus_psi_core::PsiScope`]),
//!   then declarations of the file, then the stub index (other files,
//!   marked `heuristic`: matched by name, not by import).
//! - [`find_usages`]: every identifier of a file that resolves to the same
//!   declaration; [`find_usages_across`]: same-named identifiers in other
//!   indexed files (heuristic).
//! - [`containers`], [`members`], [`structure`]: the container hierarchy.
//! - [`resolve_cross_language`]: SQL table names in injected SQL → the
//!   `CREATE TABLE` of the project's `.sql` files (heuristic).

use std::path::{Path, PathBuf};

use daedalus_lang::Language;
use daedalus_psi_core::{PsiElement, PsiFile, PsiKind, PsiScope, PsiSymbol, TextRange};
use daedalus_psi_index::{Stub, StubIndex};

/// Where a name is declared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Definition {
    /// In the same file. `element` is the binding identifier (parameters,
    /// locals) or the declaration element (functions, types, fields).
    Local {
        element: PsiElement,
        kind: PsiKind,
        /// The declared name.
        name_range: TextRange,
    },
    /// In another indexed file.
    Indexed {
        path: PathBuf,
        stub: Stub,
        /// Found by name (and kind) only, not by following imports.
        heuristic: bool,
    },
}

/// One occurrence of a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Usage {
    pub range: TextRange,
    /// The declaration's own name.
    pub is_declaration: bool,
}

/// An occurrence in another file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrossUsage {
    pub path: PathBuf,
    pub range: TextRange,
    /// Zero-based line.
    pub line: usize,
    /// Matched by spelling (and not shadowed by a local), not resolved.
    pub heuristic: bool,
}

/// `a.b` / `a::b` / `a->b`: `b` names a member of something else.
fn is_member_access(file: &PsiFile, ident: PsiElement) -> bool {
    let Some(parent) = file.parent(ident) else {
        return false;
    };
    let k = file.raw_kind(parent);
    let access = k.contains("member")
        || k.contains("field_expression")
        || k.contains("field_access")
        || k.contains("attribute")
        || k.contains("selector")
        || k.contains("navigation")
        || k.contains("scoped_identifier");
    access && file.first_child(parent) != Some(ident)
}

/// The declaration `ident` is the name of, if any.
fn declared_by(file: &PsiFile, ident: PsiElement) -> Option<PsiElement> {
    let parent = file.parent(ident)?;
    let k = file.kind(parent);
    ((k.is_declaration() || k == PsiKind::Impl)
        && file.name_range(parent) == Some(file.range(ident)))
    .then_some(parent)
}

/// Parameter or variable, for a binding identifier.
fn binding_kind(file: &PsiFile, b: PsiElement) -> PsiKind {
    for a in file.ancestors(b).take(3) {
        match file.kind(a) {
            k @ (PsiKind::Parameter | PsiKind::Variable | PsiKind::Field) => return k,
            _ if file.raw_kind(a).contains("parameter") => return PsiKind::Parameter,
            _ => {}
        }
    }
    PsiKind::Variable
}

fn local(file: &PsiFile, e: PsiElement) -> Definition {
    let (kind, name_range) = if file.kind(e) == PsiKind::Identifier {
        (binding_kind(file, e), file.range(e))
    } else {
        (
            file.kind(e),
            file.name_range(e).unwrap_or_else(|| file.range(e)),
        )
    };
    Definition::Local {
        element: e,
        kind,
        name_range,
    }
}

/// The in-file target of identifier `ident`: a binding identifier or a
/// declaration element (itself when it is one). `None` when the name is
/// not declared in this file (or is a member access we cannot type).
pub fn resolve_local(file: &PsiFile, ident: PsiElement) -> Option<PsiElement> {
    if file.is_binding(ident) {
        return Some(ident);
    }
    if let Some(d) = declared_by(file, ident) {
        return Some(d);
    }
    let name = file.name(ident)?;
    if is_member_access(file, ident) {
        return None;
    }
    let at = file.range(ident).start;
    PsiScope::new(file, file.scope_of(ident))
        .chain()
        .find_map(|s| s.lookup(name, at))
}

/// Declarations for the identifier at byte `offset`, best first. `path` is
/// this file's path as the index knows it (its own stubs are skipped).
pub fn goto_definition(
    file: &PsiFile,
    offset: u32,
    index: Option<&StubIndex>,
    path: Option<&Path>,
) -> Vec<Definition> {
    let Some(ident) = file.identifier_at(offset) else {
        return Vec::new();
    };
    let Some(name) = file.name(ident) else {
        return Vec::new();
    };
    if let Some(target) = resolve_local(file, ident) {
        return vec![local(file, target)];
    }
    let mut out: Vec<Definition> = Vec::new();
    // Members (`x.solve`): methods and fields of this file with the name.
    let member = is_member_access(file, ident);
    for s in file.symbols() {
        if s.name == name && (!member || matches!(s.kind, PsiKind::Method | PsiKind::Field)) {
            out.push(local(file, s.element));
        }
    }
    if let Some(index) = index {
        let mut hits: Vec<(&Path, &Stub)> = index
            .find(name, None)
            .into_iter()
            .filter(|(p, _)| Some(*p) != path)
            .filter(|(_, s)| !member || matches!(s.kind, PsiKind::Method | PsiKind::Field))
            .collect();
        // Types and callables before fields and variables.
        hits.sort_by_key(|(p, s)| (!(s.kind.is_type() || s.kind.is_callable()), *p));
        out.extend(hits.into_iter().map(|(p, s)| Definition::Indexed {
            path: p.to_path_buf(),
            stub: s.clone(),
            heuristic: true,
        }));
    }
    out
}

/// Every occurrence in `file` of the declaration `target` (a binding
/// identifier or a declaration element, as [`resolve_local`] returns),
/// in document order, the declaration included.
pub fn find_usages(file: &PsiFile, target: PsiElement) -> Vec<Usage> {
    let Some(name) = file.name(target) else {
        return Vec::new();
    };
    let decl_range = file.name_range(target);
    let member_like = matches!(file.kind(target), PsiKind::Method | PsiKind::Field);
    file.elements()
        .filter(|e| file.kind(*e) == PsiKind::Identifier && file.name(*e) == Some(name))
        .filter(|e| {
            resolve_local(file, *e) == Some(target) || member_like && is_member_access(file, *e)
        })
        .map(|e| Usage {
            range: file.range(e),
            is_declaration: Some(file.range(e)) == decl_range,
        })
        .collect()
}

/// Same-named identifiers in the other files of `index` (read from
/// `root.join(path)`), skipping ones bound to a local of their own file.
/// Heuristic: by spelling, not resolved through imports.
pub fn find_usages_across(
    name: &str,
    root: &Path,
    index: &StubIndex,
    skip: Option<&Path>,
) -> Vec<CrossUsage> {
    let mut out = Vec::new();
    for (rel, _) in index.files() {
        if Some(rel) == skip {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        if !text.contains(name) {
            continue;
        }
        let file = daedalus_psi_parser::parse(Language::from_path(rel), &text);
        for e in file.elements() {
            if file.kind(e) != PsiKind::Identifier || file.name(e) != Some(name) {
                continue;
            }
            // A parameter or local of the same name is something else.
            if resolve_local(&file, e).is_some_and(|t| file.kind(t) == PsiKind::Identifier) {
                continue;
            }
            out.push(CrossUsage {
                path: rel.to_path_buf(),
                range: file.range(e),
                line: file.line_of(file.range(e).start),
                heuristic: true,
            });
        }
    }
    out
}

/// The containers around `e` (class, impl, module, …), outermost first.
pub fn containers(file: &PsiFile, e: PsiElement) -> Vec<PsiElement> {
    let mut v: Vec<PsiElement> = file
        .ancestors(e)
        .filter(|a| file.kind(*a).is_container())
        .collect();
    v.reverse();
    v
}

/// The symbols directly inside `container` (its methods, fields, nested
/// types).
pub fn members(file: &PsiFile, container: PsiElement) -> Vec<PsiSymbol> {
    file.symbols()
        .into_iter()
        .filter(|s| s.container == Some(container))
        .collect()
}

/// A symbol with the symbols it contains.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HierarchyNode {
    pub symbol: PsiSymbol,
    pub children: Vec<HierarchyNode>,
}

/// The symbol `e` belongs to: the nearest enclosing symbol, where an
/// `impl T` counts as the type `T` declared in the same file.
fn owner(file: &PsiFile, all: &[PsiSymbol], e: PsiElement) -> Option<PsiElement> {
    file.ancestors(e).find_map(|a| {
        if all.iter().any(|x| x.element == a) {
            return Some(a);
        }
        if file.kind(a) == PsiKind::Impl {
            let name = file.name(a)?;
            return all
                .iter()
                .find(|x| x.kind.is_type() && x.name == name)
                .map(|x| x.element);
        }
        None
    })
}

/// The file's symbols as a tree: types with their members; the methods
/// of an `impl T` go under the type `T` of the same file.
pub fn structure(file: &PsiFile) -> Vec<HierarchyNode> {
    let symbols = file.symbols();
    fn build(file: &PsiFile, all: &[PsiSymbol], parent: Option<PsiElement>) -> Vec<HierarchyNode> {
        all.iter()
            .filter(|s| owner(file, all, s.element) == parent)
            .map(|s| HierarchyNode {
                symbol: s.clone(),
                children: build(file, all, Some(s.element)),
            })
            .collect()
    }
    build(file, &symbols, None)
}

/// Resolve a name used in one language but declared in another. For now
/// one case: a table named in SQL injected into a string literal
/// (`"SELECT * FROM users"` in Python, Rust, JS/TS, PHP, …) resolves to
/// the `CREATE TABLE users` statements of the project's `.sql` files
/// (those in `index`, read from `root`). Heuristic: by name, schema
/// prefixes ignored, no database connection. `host` is the language
/// `file` was parsed as.
// STUB(v6): other cross-language links (templates calling scripts, JNI,
// FFI, CSS classes used from HTML) are not resolved yet.
pub fn resolve_cross_language(
    file: &PsiFile,
    host: Language,
    offset: u32,
    index: Option<&StubIndex>,
    root: Option<&Path>,
) -> Vec<Definition> {
    let (Some(index), Some(root)) = (index, root) else {
        return Vec::new();
    };
    let sql = daedalus_psi_inject::sql_language();
    let Some(inj) = daedalus_psi_inject::injection_at(file, host, offset)
        .filter(|i| i.language == sql && i.in_string())
    else {
        return Vec::new();
    };
    let Some(at) = inj.map.to_injected(offset) else {
        return Vec::new();
    };
    let Some(table) = daedalus_psi_inject::sql::table_refs(&inj.text)
        .into_iter()
        .find(|t| t.range.contains_inclusive(at))
    else {
        return Vec::new();
    };
    let name = daedalus_psi_inject::sql::unqualified(&table.text).to_owned();
    let mut out = Vec::new();
    for (rel, _) in index.files() {
        if Language::detect(rel) != sql {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(root.join(rel)) else {
            continue;
        };
        for (n, r) in daedalus_psi_inject::sql::created_tables(&text) {
            if !n.eq_ignore_ascii_case(&name) {
                continue;
            }
            let line = text[..r.start as usize].matches('\n').count() as u32;
            out.push(Definition::Indexed {
                path: rel.to_path_buf(),
                stub: Stub {
                    name: n,
                    kind: PsiKind::Struct,
                    range: r,
                    name_range: r,
                    line,
                    container: None,
                },
                heuristic: true,
            });
        }
    }
    out.sort_by(|a, b| match (a, b) {
        (Definition::Indexed { path: x, .. }, Definition::Indexed { path: y, .. }) => x.cmp(y),
        _ => std::cmp::Ordering::Equal,
    });
    out
}

#[cfg(test)]
mod tests;
