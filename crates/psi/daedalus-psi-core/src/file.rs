//! [`PsiFile`]: one parsed file as an arena of elements, and the queries
//! over it. Built with [`PsiBuilder`] (by `daedalus-psi-parser` from a
//! tree-sitter tree, or by [`crate::lexical`] without a grammar).

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use crate::kind::PsiKind;
use crate::range::TextRange;

const NONE: u32 = u32::MAX;

/// An element of a [`PsiFile`]: a compact index into its arena. Only
/// meaningful together with the file that produced it (and its version).
/// Elements are numbered in document pre-order, so an element's
/// descendants are exactly the ids `id + 1 .. subtree_end`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PsiElement(pub u32);

impl PsiElement {
    /// The file element; every file has it.
    pub const ROOT: PsiElement = PsiElement(0);

    pub fn index(self) -> usize {
        self.0 as usize
    }
}

/// Bit flags on an element.
const BINDING: u8 = 1;

/// An interned raw (grammar) kind of a [`PsiBuilder`] / [`PsiFile`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RawKind(pub u16);

#[derive(Clone, Debug)]
struct Node {
    kind: PsiKind,
    flags: u8,
    raw: RawKind,
    range: TextRange,
    name: Option<TextRange>,
    parent: u32,
    first_child: u32,
    next_sibling: u32,
    /// One past the id of the last descendant.
    subtree_end: u32,
    /// For binding identifiers: the scope element the name is visible in.
    scope: u32,
}

/// One parsed file: language, version, the text and the element arena.
/// Plain owned data (`Send + Sync`, cheap to clone: the text is shared),
/// so it can be cached and handed to other threads.
#[derive(Clone)]
pub struct PsiFile {
    language: String,
    version: u64,
    text: Arc<str>,
    nodes: Vec<Node>,
    /// Raw kind names, indexed by [`RawKind`].
    raw_kinds: Vec<Box<str>>,
    line_starts: Vec<u32>,
}

impl fmt::Debug for PsiFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PsiFile")
            .field("language", &self.language)
            .field("version", &self.version)
            .field("bytes", &self.text.len())
            .field("elements", &self.nodes.len())
            .finish()
    }
}

/// A declaration for outlines and the stub index (see [`PsiFile::symbols`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PsiSymbol {
    pub element: PsiElement,
    pub name: String,
    pub kind: PsiKind,
    /// The whole declaration, body included.
    pub range: TextRange,
    /// Just the name.
    pub name_range: TextRange,
    /// The nearest enclosing container (class, struct, impl, module, …).
    pub container: Option<PsiElement>,
    /// Number of enclosing containers (0 = top level).
    pub depth: usize,
}

/// What a [`PsiVisitor`] wants next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WalkControl {
    Continue,
    /// Do not enter this element's children (its `leave` still runs).
    SkipChildren,
    /// End the walk now.
    Stop,
}

/// A pre-order walk over a file ([`PsiFile::accept`]).
pub trait PsiVisitor {
    fn enter(&mut self, file: &PsiFile, element: PsiElement) -> WalkControl;
    fn leave(&mut self, _file: &PsiFile, _element: PsiElement) {}
}

impl PsiFile {
    // ---- metadata -------------------------------------------------------

    /// Language id as the parser named it (`"Rust"`, `"Python"`, …).
    pub fn language(&self) -> &str {
        &self.language
    }

    /// Document version the file was built from (bumped on every edit).
    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// The shared text (no copy).
    pub fn text_arc(&self) -> Arc<str> {
        self.text.clone()
    }

    /// Number of elements (the root included).
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Never true: a file always has its root.
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub fn root(&self) -> PsiElement {
        PsiElement::ROOT
    }

    /// Every element in document pre-order.
    pub fn elements(&self) -> impl DoubleEndedIterator<Item = PsiElement> + '_ {
        (0..self.nodes.len() as u32).map(PsiElement)
    }

    // ---- one element ----------------------------------------------------

    fn node(&self, e: PsiElement) -> &Node {
        &self.nodes[e.index()]
    }

    pub fn kind(&self, e: PsiElement) -> PsiKind {
        self.node(e).kind
    }

    /// The grammar's node kind (`"function_item"`, `"ERROR"`, `"line"`).
    pub fn raw_kind(&self, e: PsiElement) -> &str {
        &self.raw_kinds[self.node(e).raw.0 as usize]
    }

    pub fn range(&self, e: PsiElement) -> TextRange {
        self.node(e).range
    }

    /// The element's text.
    pub fn text_of(&self, e: PsiElement) -> &str {
        self.slice(self.range(e))
    }

    /// Text in `r`, or "" when `r` is out of bounds or splits a char.
    pub fn slice(&self, r: TextRange) -> &str {
        self.text.get(r.as_range()).unwrap_or("")
    }

    /// Range of the declared name (declarations, impls, calls: the callee;
    /// identifiers: themselves).
    pub fn name_range(&self, e: PsiElement) -> Option<TextRange> {
        let n = self.node(e);
        n.name
            .or_else(|| (n.kind == PsiKind::Identifier).then_some(n.range))
    }

    pub fn name(&self, e: PsiElement) -> Option<&str> {
        self.name_range(e).map(|r| self.slice(r))
    }

    pub fn parent(&self, e: PsiElement) -> Option<PsiElement> {
        opt(self.node(e).parent)
    }

    pub fn first_child(&self, e: PsiElement) -> Option<PsiElement> {
        opt(self.node(e).first_child)
    }

    pub fn next_sibling(&self, e: PsiElement) -> Option<PsiElement> {
        opt(self.node(e).next_sibling)
    }

    pub fn children(&self, e: PsiElement) -> Children<'_> {
        Children {
            file: self,
            next: self.node(e).first_child,
        }
    }

    /// Strict ancestors, innermost first (the root last).
    pub fn ancestors(&self, e: PsiElement) -> Ancestors<'_> {
        Ancestors {
            file: self,
            next: self.node(e).parent,
        }
    }

    /// `e` followed by its ancestors.
    pub fn ancestors_and_self(&self, e: PsiElement) -> impl Iterator<Item = PsiElement> + '_ {
        std::iter::once(e).chain(self.ancestors(e))
    }

    /// Strict descendants in pre-order.
    pub fn descendants(&self, e: PsiElement) -> impl DoubleEndedIterator<Item = PsiElement> + '_ {
        (e.0 + 1..self.node(e).subtree_end).map(PsiElement)
    }

    /// Descendants that carry a name (declarations, identifiers, calls).
    pub fn named_descendants(&self, e: PsiElement) -> impl Iterator<Item = PsiElement> + '_ {
        self.descendants(e)
            .filter(move |d| self.name_range(*d).is_some())
    }

    /// Whether `a` is `b` or inside it.
    pub fn is_within(&self, a: PsiElement, b: PsiElement) -> bool {
        a.0 >= b.0 && a.0 < self.node(b).subtree_end
    }

    /// An identifier that introduces a name (parameter, `let x`, `x = …`
    /// in Python, a `for` variable, …).
    pub fn is_binding(&self, e: PsiElement) -> bool {
        self.node(e).flags & BINDING != 0
    }

    /// For a binding identifier: the scope its name is visible in.
    pub fn binding_scope(&self, e: PsiElement) -> Option<PsiElement> {
        opt(self.node(e).scope)
    }

    // ---- position queries -----------------------------------------------

    /// The deepest element whose range contains `offset` (`start <= offset
    /// < end`); the root when no child does.
    pub fn element_at(&self, offset: u32) -> PsiElement {
        let mut cur = PsiElement::ROOT;
        'down: loop {
            for c in self.children(cur) {
                let r = self.range(c);
                if r.contains(offset) {
                    cur = c;
                    continue 'down;
                }
                if r.start > offset {
                    break;
                }
            }
            return cur;
        }
    }

    /// The identifier under a caret at `offset`: the one containing it, or
    /// the one ending right before it (`foo|`).
    pub fn identifier_at(&self, offset: u32) -> Option<PsiElement> {
        let hit = |o: u32| {
            let e = self.element_at(o);
            (self.kind(e) == PsiKind::Identifier).then_some(e)
        };
        hit(offset).or_else(|| offset.checked_sub(1).and_then(hit))
    }

    /// The smallest element covering all of `range`.
    pub fn covering_element(&self, range: TextRange) -> PsiElement {
        let mut cur = PsiElement::ROOT;
        'down: loop {
            for c in self.children(cur) {
                let r = self.range(c);
                if r.contains_range(range) && !(range.is_empty() && r.end == range.start) {
                    cur = c;
                    continue 'down;
                }
                if r.start > range.end {
                    break;
                }
            }
            return cur;
        }
    }

    /// Zero-based line of a byte offset.
    pub fn line_of(&self, offset: u32) -> usize {
        self.line_starts
            .partition_point(|&s| s <= offset)
            .saturating_sub(1)
    }

    /// Zero-based (line, byte column) of a byte offset.
    pub fn line_col(&self, offset: u32) -> (usize, usize) {
        let line = self.line_of(offset);
        (line, (offset - self.line_starts[line]) as usize)
    }

    /// Byte offset where `line` starts (the end of the text past the last).
    pub fn line_start(&self, line: usize) -> u32 {
        self.line_starts
            .get(line)
            .copied()
            .unwrap_or(self.text.len() as u32)
    }

    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    // ---- structure ------------------------------------------------------

    /// Syntax errors the parser recovered from.
    pub fn errors(&self) -> impl Iterator<Item = PsiElement> + '_ {
        self.elements().filter(|e| self.kind(*e) == PsiKind::Error)
    }

    pub fn has_errors(&self) -> bool {
        self.errors().next().is_some()
    }

    /// The nearest strict ancestor that names its contents (class, struct,
    /// interface, enum, impl, module).
    pub fn container_of(&self, e: PsiElement) -> Option<PsiElement> {
        self.ancestors(e).find(|a| self.kind(*a).is_container())
    }

    /// The nearest strict ancestor that is a scope (the root at worst).
    pub fn scope_of(&self, e: PsiElement) -> PsiElement {
        self.ancestors(e)
            .find(|a| self.kind(*a).is_scope())
            .unwrap_or(PsiElement::ROOT)
    }

    /// Named structural declarations (types, functions, methods, modules,
    /// fields) plus variables outside any function, in document order.
    pub fn symbols(&self) -> Vec<PsiSymbol> {
        let mut out = Vec::new();
        for e in self.elements() {
            let kind = self.kind(e);
            let wanted = kind.is_structural()
                || kind == PsiKind::Variable
                    && !self.ancestors(e).any(|a| self.kind(a).is_callable());
            if !wanted {
                continue;
            }
            let Some(name_range) = self.name_range(e) else {
                continue;
            };
            let name = self.slice(name_range);
            if name.is_empty() {
                continue;
            }
            let containers = self.ancestors(e).filter(|a| self.kind(*a).is_container());
            let depth = containers.clone().count();
            out.push(PsiSymbol {
                element: e,
                name: name.to_owned(),
                kind,
                range: self.range(e),
                name_range,
                container: containers.into_iter().next(),
                depth,
            });
        }
        out
    }

    /// Walk the whole file in pre-order.
    pub fn accept(&self, visitor: &mut dyn PsiVisitor) {
        self.accept_from(PsiElement::ROOT, visitor);
    }

    /// Walk `start` and its subtree in pre-order.
    pub fn accept_from(&self, start: PsiElement, visitor: &mut dyn PsiVisitor) {
        // (element, entered): leave runs when popped the second time.
        let mut stack = vec![(start, false)];
        while let Some((e, entered)) = stack.pop() {
            if entered {
                visitor.leave(self, e);
                continue;
            }
            match visitor.enter(self, e) {
                WalkControl::Stop => return,
                WalkControl::SkipChildren => visitor.leave(self, e),
                WalkControl::Continue => {
                    stack.push((e, true));
                    let kids: Vec<PsiElement> = self.children(e).collect();
                    stack.extend(kids.into_iter().rev().map(|k| (k, false)));
                }
            }
        }
    }

    /// An indented dump (`Kind raw "name" start..end`), for tests and
    /// debugging.
    pub fn dump(&self) -> String {
        let mut s = String::new();
        for e in self.elements() {
            let depth = self.ancestors(e).count();
            let name = self.name(e).map(|n| format!(" {n:?}")).unwrap_or_default();
            let bind = if self.is_binding(e) { " (binds)" } else { "" };
            s.push_str(&format!(
                "{}{:?} {}{name}{bind} {:?}\n",
                "  ".repeat(depth),
                self.kind(e),
                self.raw_kind(e),
                self.range(e)
            ));
        }
        s
    }
}

fn opt(v: u32) -> Option<PsiElement> {
    (v != NONE).then_some(PsiElement(v))
}

/// Children of an element ([`PsiFile::children`]).
pub struct Children<'f> {
    file: &'f PsiFile,
    next: u32,
}

impl Iterator for Children<'_> {
    type Item = PsiElement;
    fn next(&mut self) -> Option<PsiElement> {
        let e = opt(self.next)?;
        self.next = self.file.node(e).next_sibling;
        Some(e)
    }
}

/// Ancestors of an element ([`PsiFile::ancestors`]).
#[derive(Clone)]
pub struct Ancestors<'f> {
    file: &'f PsiFile,
    next: u32,
}

impl Iterator for Ancestors<'_> {
    type Item = PsiElement;
    fn next(&mut self) -> Option<PsiElement> {
        let e = opt(self.next)?;
        self.next = self.file.node(e).parent;
        Some(e)
    }
}

/// Builds a [`PsiFile`] in document pre-order: `open` an element (a child
/// of the innermost open one), add its children, `close` it. Children must
/// be added in source order and lie within their parent.
pub struct PsiBuilder {
    file: PsiFile,
    /// Open elements: (id, last child so far).
    stack: Vec<(u32, u32)>,
    raw_ids: HashMap<Box<str>, RawKind>,
}

impl PsiBuilder {
    /// Starts with the open root element (`PsiKind::File`, `root_raw`)
    /// spanning the whole text.
    pub fn new(
        language: impl Into<String>,
        text: impl Into<Arc<str>>,
        version: u64,
        root_raw: &str,
    ) -> Self {
        let text: Arc<str> = text.into();
        let len = u32::try_from(text.len()).unwrap_or(u32::MAX);
        let mut b = Self {
            file: PsiFile {
                language: language.into(),
                version,
                text,
                nodes: Vec::new(),
                raw_kinds: Vec::new(),
                line_starts: Vec::new(),
            },
            stack: Vec::new(),
            raw_ids: HashMap::new(),
        };
        b.open(PsiKind::File, root_raw, TextRange::new(0, len));
        b
    }

    /// The text being described.
    pub fn text(&self) -> &str {
        &self.file.text
    }

    /// The innermost open element.
    pub fn current(&self) -> PsiElement {
        PsiElement(self.stack.last().map_or(0, |s| s.0))
    }

    /// Number of open elements (the root counts).
    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    /// The id of raw kind name `raw` (interned once per file; cache it to
    /// skip the lookup, see [`Self::open_raw`]).
    pub fn intern(&mut self, raw: &str) -> RawKind {
        if let Some(k) = self.raw_ids.get(raw) {
            return *k;
        }
        let k = RawKind(u16::try_from(self.file.raw_kinds.len()).unwrap_or(u16::MAX));
        self.file.raw_kinds.push(raw.into());
        self.raw_ids.insert(raw.into(), k);
        k
    }

    pub fn open(&mut self, kind: PsiKind, raw: &str, range: TextRange) -> PsiElement {
        let raw = self.intern(raw);
        self.open_raw(kind, raw, range)
    }

    /// [`Self::open`] with an interned raw kind.
    pub fn open_raw(&mut self, kind: PsiKind, raw: RawKind, range: TextRange) -> PsiElement {
        let id = self.file.nodes.len() as u32;
        let parent = match self.stack.last_mut() {
            Some((p, last)) => {
                let p = *p;
                if *last == NONE {
                    self.file.nodes[p as usize].first_child = id;
                } else {
                    self.file.nodes[*last as usize].next_sibling = id;
                }
                *last = id;
                p
            }
            None => NONE,
        };
        self.file.nodes.push(Node {
            kind,
            flags: 0,
            raw,
            range,
            name: None,
            parent,
            first_child: NONE,
            next_sibling: NONE,
            subtree_end: id + 1,
            scope: NONE,
        });
        self.stack.push((id, NONE));
        PsiElement(id)
    }

    /// Close the innermost open element.
    pub fn close(&mut self) {
        if let Some((id, _)) = self.stack.pop() {
            self.file.nodes[id as usize].subtree_end = self.file.nodes.len() as u32;
        }
    }

    /// Open and close an element without children.
    pub fn leaf(&mut self, kind: PsiKind, raw: &str, range: TextRange) -> PsiElement {
        let e = self.open(kind, raw, range);
        self.close();
        e
    }

    pub fn kind(&self, e: PsiElement) -> PsiKind {
        self.file.nodes[e.index()].kind
    }

    pub fn range(&self, e: PsiElement) -> TextRange {
        self.file.nodes[e.index()].range
    }

    pub fn parent(&self, e: PsiElement) -> Option<PsiElement> {
        opt(self.file.nodes[e.index()].parent)
    }

    pub fn set_kind(&mut self, e: PsiElement, kind: PsiKind) {
        self.file.nodes[e.index()].kind = kind;
    }

    pub fn set_name(&mut self, e: PsiElement, name: TextRange) {
        self.file.nodes[e.index()].name = Some(name);
    }

    /// Mark identifier `e` as binding a name visible in `scope`.
    pub fn mark_binding(&mut self, e: PsiElement, scope: PsiElement) {
        let n = &mut self.file.nodes[e.index()];
        n.flags |= BINDING;
        n.scope = scope.0;
    }

    /// Close everything still open and return the file.
    pub fn finish(mut self) -> PsiFile {
        while !self.stack.is_empty() {
            self.close();
        }
        let mut starts = vec![0u32];
        for (i, b) in self.file.text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(i as u32 + 1);
            }
        }
        self.file.line_starts = starts;
        self.file
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// fn f(a) { g(a) }
    fn sample() -> PsiFile {
        let text = "fn f(a) { g(a) }";
        let mut b = PsiBuilder::new("Test", text, 7, "source_file");
        let f = b.open(PsiKind::Function, "function_item", TextRange::new(0, 16));
        b.set_name(f, TextRange::new(3, 4));
        b.leaf(PsiKind::Identifier, "identifier", TextRange::new(3, 4));
        let p = b.open(PsiKind::Parameter, "parameter", TextRange::new(5, 6));
        let a = b.leaf(PsiKind::Identifier, "identifier", TextRange::new(5, 6));
        b.set_name(p, TextRange::new(5, 6));
        b.mark_binding(a, f);
        b.close();
        b.open(PsiKind::Block, "block", TextRange::new(8, 16));
        let call = b.open(PsiKind::Call, "call_expression", TextRange::new(10, 14));
        b.set_name(call, TextRange::new(10, 11));
        b.leaf(PsiKind::Identifier, "identifier", TextRange::new(10, 11));
        b.leaf(PsiKind::Identifier, "identifier", TextRange::new(12, 13));
        b.finish()
    }

    #[test]
    fn tree_shape_and_queries() {
        let f = sample();
        assert_eq!(f.version(), 7);
        assert_eq!(f.len(), 9);
        let func = f.first_child(f.root()).unwrap();
        assert_eq!(f.kind(func), PsiKind::Function);
        assert_eq!(f.name(func), Some("f"));
        let kinds: Vec<PsiKind> = f.children(func).map(|c| f.kind(c)).collect();
        assert_eq!(
            kinds,
            [PsiKind::Identifier, PsiKind::Parameter, PsiKind::Block]
        );
        assert_eq!(f.descendants(func).count(), 7);
        let at = f.element_at(12);
        assert_eq!(f.text_of(at), "a");
        assert_eq!(f.kind(f.parent(at).unwrap()), PsiKind::Call);
        let chain: Vec<PsiKind> = f.ancestors(at).map(|a| f.kind(a)).collect();
        assert_eq!(
            chain,
            [
                PsiKind::Call,
                PsiKind::Block,
                PsiKind::Function,
                PsiKind::File
            ]
        );
        assert_eq!(f.identifier_at(13), Some(at));
        assert_eq!(f.scope_of(at), PsiElement(5));
        let param_id = f.element_at(5);
        assert!(f.is_binding(param_id));
        assert_eq!(f.binding_scope(param_id), Some(func));
        assert_eq!(f.named_descendants(f.root()).count(), 7);
        assert_eq!(f.covering_element(TextRange::new(10, 14)).0, 6);
        assert!(f.is_within(at, func) && !f.is_within(func, at));
        let syms = f.symbols();
        assert_eq!(syms.len(), 1);
        assert_eq!((syms[0].name.as_str(), syms[0].depth), ("f", 0));
    }

    #[test]
    fn visitor_skips_and_stops() {
        struct V(Vec<PsiKind>, usize);
        impl PsiVisitor for V {
            fn enter(&mut self, f: &PsiFile, e: PsiElement) -> WalkControl {
                self.0.push(f.kind(e));
                match f.kind(e) {
                    PsiKind::Parameter => WalkControl::SkipChildren,
                    PsiKind::Call => WalkControl::Stop,
                    _ => WalkControl::Continue,
                }
            }
            fn leave(&mut self, _: &PsiFile, _: PsiElement) {
                self.1 += 1;
            }
        }
        let f = sample();
        let mut v = V(Vec::new(), 0);
        f.accept(&mut v);
        assert_eq!(
            v.0,
            [
                PsiKind::File,
                PsiKind::Function,
                PsiKind::Identifier,
                PsiKind::Parameter,
                PsiKind::Block,
                PsiKind::Call
            ]
        );
        // Identifier and the skipped parameter left; the walk stopped inside.
        assert_eq!(v.1, 2);
    }

    #[test]
    fn lines() {
        let f = PsiBuilder::new("Test", "ab\ncd\n", 0, "f").finish();
        assert_eq!(f.line_count(), 3);
        assert_eq!(f.line_col(4), (1, 1));
        assert_eq!(f.line_of(6), 2);
        assert_eq!(f.line_start(1), 3);
    }

    #[test]
    fn files_are_send_and_sync() {
        fn check<T: Send + Sync>() {}
        check::<PsiFile>();
    }
}
