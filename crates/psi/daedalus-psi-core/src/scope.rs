//! Scopes: where names are visible. A scope is an element whose kind
//! [`PsiKind::is_scope`] (file, module, type, impl, callable, block).
//! Bindings (parameters, locals) carry their scope explicitly, set by the
//! parser per language (block scope in Rust/JS/Java/C/Go, function scope
//! in Python); declarations (functions, types, fields) belong to their
//! [`owner_scope`].

use crate::file::{PsiElement, PsiFile};
use crate::kind::PsiKind;

/// A view of one scope of a file.
#[derive(Clone, Copy, Debug)]
pub struct PsiScope<'f> {
    file: &'f PsiFile,
    element: PsiElement,
}

/// The scope a declaration belongs to: its nearest scope ancestor, where a
/// body block (`{ … }` of a function or class) counts as its owner, so a
/// method belongs to its class and a nested function to its function.
pub fn owner_scope(file: &PsiFile, e: PsiElement) -> PsiElement {
    for a in file.ancestors(e) {
        let k = file.kind(a);
        if !k.is_scope() {
            continue;
        }
        if k == PsiKind::Block
            && file
                .parent(a)
                .is_some_and(|p| file.kind(p).is_declaration() || file.kind(p).is_container())
        {
            continue;
        }
        return a;
    }
    PsiElement::ROOT
}

impl<'f> PsiScope<'f> {
    /// `element` should be a scope element; any element works (the root
    /// is the file scope).
    pub fn new(file: &'f PsiFile, element: PsiElement) -> Self {
        Self { file, element }
    }

    /// The innermost scope containing `offset`.
    pub fn at(file: &'f PsiFile, offset: u32) -> Self {
        let e = file.element_at(offset);
        let s = file
            .ancestors_and_self(e)
            .find(|a| file.kind(*a).is_scope())
            .unwrap_or(PsiElement::ROOT);
        Self::new(file, s)
    }

    pub fn element(&self) -> PsiElement {
        self.element
    }

    pub fn kind(&self) -> PsiKind {
        self.file.kind(self.element)
    }

    /// The enclosing scope; `None` for the file.
    pub fn parent(&self) -> Option<PsiScope<'f>> {
        (self.element != PsiElement::ROOT)
            .then(|| Self::new(self.file, self.file.scope_of(self.element)))
    }

    /// This scope and every enclosing one, innermost first.
    pub fn chain(&self) -> impl Iterator<Item = PsiScope<'f>> {
        std::iter::successors(Some(*self), |s| s.parent())
    }

    /// Binding identifiers (parameters, locals) visible in this scope.
    pub fn bindings(&self) -> impl Iterator<Item = PsiElement> + 'f {
        let (file, me) = (self.file, self.element);
        file.descendants(me)
            .filter(move |d| file.is_binding(*d) && file.binding_scope(*d) == Some(me))
    }

    /// Named declarations (types, callables, modules, fields) owned by this
    /// scope. Variables and parameters are reached through [`Self::bindings`].
    pub fn declarations(&self) -> impl Iterator<Item = PsiElement> + 'f {
        let (file, me) = (self.file, self.element);
        file.descendants(me).filter(move |d| {
            let k = file.kind(*d);
            k.is_declaration()
                && !matches!(k, PsiKind::Variable | PsiKind::Parameter)
                && file.name_range(*d).is_some()
                && owner_scope(file, *d) == me
        })
    }

    /// The element declaring `name` in this scope, as seen from byte
    /// `offset`: the last binding of the name before `offset` (not the one
    /// whose own initializer holds `offset`), else a
    /// declaration of it, else its first binding (a parameter or a name
    /// bound later in a loop). `None` when this scope does not declare it.
    pub fn lookup(&self, name: &str, offset: u32) -> Option<PsiElement> {
        let file = self.file;
        let spelled = |e: &PsiElement| file.name(*e) == Some(name);
        let bindings: Vec<PsiElement> = self.bindings().filter(spelled).collect();
        // `let x = x + 1`: the right side still sees the earlier `x`.
        let initialising = |b: PsiElement| {
            file.parent(b).is_some_and(|p| {
                file.kind(p) == PsiKind::Variable
                    && file.range(p).contains(offset)
                    && !file.range(b).contains_inclusive(offset)
            })
        };
        if let Some(b) = bindings
            .iter()
            .rev()
            .find(|b| file.range(**b).start <= offset && !initialising(**b))
        {
            return Some(*b);
        }
        self.declarations()
            .find(spelled)
            .or_else(|| bindings.first().copied())
    }
}
