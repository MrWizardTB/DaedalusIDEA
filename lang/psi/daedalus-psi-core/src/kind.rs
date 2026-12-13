//! The normalized element kinds shared by every language.

use std::fmt;

/// What an element is, independent of the grammar. The grammar's own node
/// kind stays available as [`crate::PsiFile::raw_kind`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PsiKind {
    /// The root of every file.
    File,
    /// `mod m {}`, a C++ namespace, a Kotlin/TS module or namespace.
    Module,
    /// A free function, lambda or closure.
    Function,
    /// A function declared in a class, struct, trait/interface or `impl`.
    Method,
    Class,
    Struct,
    Enum,
    /// A trait, interface or protocol.
    Interface,
    /// A Rust `impl` block (named after its type).
    Impl,
    /// A field, property, enum variant or constant member.
    Field,
    /// A variable binding (`let`, assignment, declarator, constant).
    Variable,
    Parameter,
    Import,
    Block,
    Call,
    Identifier,
    StringLiteral,
    Comment,
    /// A syntax error the parser recovered from (tree-sitter `ERROR` or a
    /// missing token); the elements around it stay usable.
    Error,
    Other,
}

impl PsiKind {
    pub const ALL: [PsiKind; 20] = [
        Self::File,
        Self::Module,
        Self::Function,
        Self::Method,
        Self::Class,
        Self::Struct,
        Self::Enum,
        Self::Interface,
        Self::Impl,
        Self::Field,
        Self::Variable,
        Self::Parameter,
        Self::Import,
        Self::Block,
        Self::Call,
        Self::Identifier,
        Self::StringLiteral,
        Self::Comment,
        Self::Error,
        Self::Other,
    ];

    /// Stable lowercase name (persisted by the stub index).
    pub fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Module => "module",
            Self::Function => "function",
            Self::Method => "method",
            Self::Class => "class",
            Self::Struct => "struct",
            Self::Enum => "enum",
            Self::Interface => "interface",
            Self::Impl => "impl",
            Self::Field => "field",
            Self::Variable => "variable",
            Self::Parameter => "parameter",
            Self::Import => "import",
            Self::Block => "block",
            Self::Call => "call",
            Self::Identifier => "identifier",
            Self::StringLiteral => "string",
            Self::Comment => "comment",
            Self::Error => "error",
            Self::Other => "other",
        }
    }

    /// Inverse of [`Self::as_str`].
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.as_str() == s)
    }

    /// Class, struct, enum or interface.
    pub fn is_type(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Struct | Self::Enum | Self::Interface
        )
    }

    /// Function or method.
    pub fn is_callable(self) -> bool {
        matches!(self, Self::Function | Self::Method)
    }

    /// Declares a name (types, callables, fields, variables, parameters,
    /// modules). `Impl` names a type but declares nothing new.
    pub fn is_declaration(self) -> bool {
        self.is_type()
            || self.is_callable()
            || matches!(
                self,
                Self::Module | Self::Field | Self::Variable | Self::Parameter
            )
    }

    /// Names the symbols declared inside it (their `container`).
    pub fn is_container(self) -> bool {
        self.is_type() || matches!(self, Self::Module | Self::Impl)
    }

    /// Opens a scope for names (blocks, callables, containers, the file).
    pub fn is_scope(self) -> bool {
        self.is_container() || self.is_callable() || matches!(self, Self::Block | Self::File)
    }

    /// Shown in outlines and the symbol index: types, callables, modules,
    /// fields (not parameters or locals).
    pub fn is_structural(self) -> bool {
        self.is_type() || self.is_callable() || matches!(self, Self::Module | Self::Field)
    }

    /// Short human name ("Method", "Interface").
    pub fn label(self) -> &'static str {
        match self {
            Self::File => "File",
            Self::Module => "Module",
            Self::Function => "Function",
            Self::Method => "Method",
            Self::Class => "Class",
            Self::Struct => "Struct",
            Self::Enum => "Enum",
            Self::Interface => "Interface",
            Self::Impl => "Impl",
            Self::Field => "Field",
            Self::Variable => "Variable",
            Self::Parameter => "Parameter",
            Self::Import => "Import",
            Self::Block => "Block",
            Self::Call => "Call",
            Self::Identifier => "Identifier",
            Self::StringLiteral => "String",
            Self::Comment => "Comment",
            Self::Error => "Error",
            Self::Other => "Other",
        }
    }
}

impl fmt::Display for PsiKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_round_trip() {
        for k in PsiKind::ALL {
            assert_eq!(PsiKind::parse(k.as_str()), Some(k));
        }
        assert_eq!(PsiKind::parse("nope"), None);
        assert!(PsiKind::Struct.is_type() && PsiKind::Impl.is_container());
        assert!(!PsiKind::Impl.is_declaration());
        assert!(PsiKind::Block.is_scope() && !PsiKind::Call.is_scope());
    }
}
