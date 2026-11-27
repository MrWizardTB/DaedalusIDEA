//! Project index for Search Everywhere: every file plus class / function
//! symbols extracted with tree-sitter. Built on a background thread.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use ropey::Rope;
use tree_sitter::Node;

use crate::buffer::TextBuffer;
use crate::language::Language;
use crate::project::SKIPPED_DIRS;
use crate::syntax::Syntax;

/// Stop walking after this many files (huge folders such as `$HOME`).
pub const MAX_FILES: usize = 50_000;
/// Only parse files up to this size for symbols.
const MAX_PARSE_BYTES: u64 = 512 * 1024;
/// Only parse this many source files for symbols.
const MAX_PARSED_FILES: usize = 5_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SymbolKind {
    /// struct / enum / trait / class / interface / object / type alias
    Class,
    /// function / method
    Function,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    /// Zero-based line of the declaration.
    pub line: usize,
    /// Enclosing class / impl / module, if any.
    pub container: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSymbols {
    /// Relative to the project root.
    pub path: PathBuf,
    pub symbols: Vec<Symbol>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ProjectIndex {
    pub root: PathBuf,
    /// Relative paths, sorted.
    pub files: Vec<PathBuf>,
    pub symbols: Vec<FileSymbols>,
    /// The walk stopped at [`MAX_FILES`].
    pub truncated: bool,
}

/// Walk `root` and extract symbols. `cancel` aborts early (project switched).
pub fn build(root: &Path, cancel: &AtomicBool) -> ProjectIndex {
    let mut index = ProjectIndex {
        root: root.to_path_buf(),
        ..Default::default()
    };
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return index;
        }
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let Ok(ft) = entry.file_type() else { continue };
            if ft.is_dir() {
                if !SKIPPED_DIRS.contains(&name.as_ref()) && !ft.is_symlink() {
                    stack.push(entry.path());
                }
            } else if ft.is_file() {
                if index.files.len() >= MAX_FILES {
                    index.truncated = true;
                    break;
                }
                if let Ok(rel) = entry.path().strip_prefix(root) {
                    index.files.push(rel.to_path_buf());
                }
            }
        }
        if index.truncated {
            break;
        }
    }
    index.files.sort();

    let mut parsed = 0;
    for rel in &index.files {
        if cancel.load(Ordering::Relaxed) || parsed >= MAX_PARSED_FILES {
            break;
        }
        let lang = Language::from_path(rel);
        if matches!(
            lang,
            Language::PlainText | Language::Toml | Language::Markdown
        ) {
            continue;
        }
        let path = root.join(rel);
        if std::fs::metadata(&path)
            .map(|m| m.len())
            .unwrap_or(u64::MAX)
            > MAX_PARSE_BYTES
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        parsed += 1;
        let mut buf = TextBuffer::from_text(&text);
        let symbols = Syntax::new(lang, &mut buf)
            .map(|s| outline(lang, &s, buf.rope()))
            .unwrap_or_default();
        if !symbols.is_empty() {
            index.symbols.push(FileSymbols {
                path: rel.clone(),
                symbols,
            });
        }
    }
    index
}

fn classify(lang: Language, kind: &str) -> Option<SymbolKind> {
    use SymbolKind::*;
    Some(match (lang, kind) {
        (
            Language::Rust,
            "struct_item" | "enum_item" | "trait_item" | "union_item" | "type_item",
        ) => Class,
        (Language::Rust, "function_item" | "function_signature_item" | "macro_definition") => {
            Function
        }
        (Language::Kotlin, "class_declaration" | "object_declaration" | "type_alias") => Class,
        (Language::Kotlin, "function_declaration") => Function,
        (Language::Python, "class_definition") => Class,
        (Language::Python, "function_definition") => Function,
        (
            Language::TypeScript,
            "class_declaration"
            | "abstract_class_declaration"
            | "interface_declaration"
            | "enum_declaration"
            | "type_alias_declaration",
        ) => Class,
        (
            Language::TypeScript,
            "function_declaration" | "generator_function_declaration" | "method_definition",
        ) => Function,
        _ => return None,
    })
}

fn node_name(node: Node<'_>, rope: &Rope) -> Option<String> {
    let name_node = node.child_by_field_name("name").or_else(|| {
        // Kotlin's object / type alias keep the name as a plain identifier child.
        let mut c = node.walk();
        node.named_children(&mut c)
            .find(|n| matches!(n.kind(), "identifier" | "type_identifier"))
    })?;
    let r = name_node.byte_range();
    if r.end > rope.len_bytes() || r.is_empty() {
        return None;
    }
    Some(rope.byte_slice(r).to_string())
}

/// Containers that name the symbols inside them.
fn container_name(lang: Language, node: Node<'_>, rope: &Rope) -> Option<String> {
    if classify(lang, node.kind()) == Some(SymbolKind::Class) {
        return node_name(node, rope);
    }
    if lang == Language::Rust && node.kind() == "impl_item" {
        let ty = node.child_by_field_name("type")?;
        return Some(rope.byte_slice(ty.byte_range()).to_string());
    }
    None
}

/// Declarations in a parsed file, in source order.
pub fn outline(lang: Language, syntax: &Syntax, rope: &Rope) -> Vec<Symbol> {
    let Some(tree) = syntax.tree() else {
        return Vec::new();
    };
    let mut out = Vec::new();
    // Iterative DFS carrying the nearest container name.
    let mut stack: Vec<(Node<'_>, Option<String>)> = vec![(tree.root_node(), None)];
    while let Some((node, container)) = stack.pop() {
        if let Some(kind) = classify(lang, node.kind())
            && let Some(name) = node_name(node, rope)
        {
            out.push(Symbol {
                name,
                kind,
                line: node.start_position().row,
                container: container.clone(),
            });
        }
        let inner = container_name(lang, node, rope).or(container);
        let mut c = node.walk();
        let children: Vec<Node<'_>> = node.named_children(&mut c).collect();
        for child in children.into_iter().rev() {
            stack.push((child, inner.clone()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn symbols(lang: Language, src: &str) -> Vec<(String, SymbolKind, Option<String>)> {
        let mut buf = TextBuffer::from_text(src);
        let syn = Syntax::new(lang, &mut buf).unwrap();
        outline(lang, &syn, buf.rope())
            .into_iter()
            .map(|s| (s.name, s.kind, s.container))
            .collect()
    }

    #[test]
    fn rust_outline_with_impl_container() {
        let s = symbols(
            Language::Rust,
            "struct Maze;\nimpl Maze {\n    fn solve(&self) {}\n}\nfn main() {}\n",
        );
        use SymbolKind::*;
        assert_eq!(
            s,
            vec![
                ("Maze".into(), Class, None),
                ("solve".into(), Function, Some("Maze".into())),
                ("main".into(), Function, None),
            ]
        );
    }

    #[test]
    fn kotlin_python_typescript_outlines() {
        let kt = symbols(
            Language::Kotlin,
            crate::placeholder::file_text("ThreadSolver.kt"),
        );
        assert!(kt.contains(&("ThreadSolver".into(), SymbolKind::Class, None)));
        assert!(kt.contains(&(
            "solve".into(),
            SymbolKind::Function,
            Some("ThreadSolver".into())
        )));
        let py = symbols(Language::Python, "class A:\n    def f(self): pass\n");
        assert_eq!(py[1], ("f".into(), SymbolKind::Function, Some("A".into())));
        let ts = symbols(
            Language::TypeScript,
            "interface Cell { x: number }\nclass Maze { solve() {} }\n",
        );
        assert_eq!(ts.len(), 3);
        assert_eq!(ts[2].2.as_deref(), Some("Maze"));
    }

    #[test]
    fn builds_index_for_fixture() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample-project");
        let idx = build(&root, &AtomicBool::new(false));
        assert_eq!(
            idx.files,
            ["Cargo.toml", "README.md", "src/main.rs", "src/maze/mod.rs"].map(PathBuf::from)
        );
        let names: Vec<_> = idx
            .symbols
            .iter()
            .flat_map(|f| f.symbols.iter().map(|s| s.name.clone()))
            .collect();
        assert_eq!(names, ["main", "solve"]);
    }
}
