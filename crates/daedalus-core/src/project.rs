//! Project model: the file tree shown in the Project tool window.

use std::path::{Path, PathBuf};

/// Index of a node inside [`ProjectTree::nodes`].
pub type NodeId = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeKind {
    Root,
    Dir,
    File,
    /// Synthetic grouping such as "External Libraries".
    Group,
}

/// Version-control status badge shown after a file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VcsBadge {
    Modified,
    Added,
    Untracked,
}

impl VcsBadge {
    pub fn letter(self) -> &'static str {
        match self {
            Self::Modified => "M",
            Self::Added => "A",
            Self::Untracked => "U",
        }
    }
}

#[derive(Clone, Debug)]
pub struct TreeNode {
    pub name: String,
    pub kind: NodeKind,
    pub path: Option<PathBuf>,
    /// Dim text after the name (the root shows its location).
    pub detail: Option<String>,
    pub vcs: Option<VcsBadge>,
    pub children: Vec<NodeId>,
    pub expanded: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ProjectTree {
    pub nodes: Vec<TreeNode>,
    pub roots: Vec<NodeId>,
}

/// A row of the flattened, currently-visible tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VisibleRow {
    pub id: NodeId,
    pub depth: usize,
}

impl ProjectTree {
    pub fn add(&mut self, parent: Option<NodeId>, node: TreeNode) -> NodeId {
        let id = self.nodes.len();
        self.nodes.push(node);
        match parent {
            Some(p) => self.nodes[p].children.push(id),
            None => self.roots.push(id),
        }
        id
    }

    pub fn node(&self, id: NodeId) -> &TreeNode {
        &self.nodes[id]
    }

    pub fn toggle(&mut self, id: NodeId) {
        if let Some(n) = self.nodes.get_mut(id) {
            n.expanded = !n.expanded;
        }
    }

    pub fn is_expandable(&self, id: NodeId) -> bool {
        let n = &self.nodes[id];
        n.kind != NodeKind::File || !n.children.is_empty()
    }

    /// Depth-first list of rows whose ancestors are all expanded.
    pub fn visible_rows(&self) -> Vec<VisibleRow> {
        let mut out = Vec::new();
        let mut stack: Vec<VisibleRow> = self
            .roots
            .iter()
            .rev()
            .map(|&id| VisibleRow { id, depth: 0 })
            .collect();
        while let Some(row) = stack.pop() {
            out.push(row);
            let node = &self.nodes[row.id];
            if node.expanded {
                stack.extend(node.children.iter().rev().map(|&id| VisibleRow {
                    id,
                    depth: row.depth + 1,
                }));
            }
        }
        out
    }

    pub fn find_path(&self, path: &Path) -> Option<NodeId> {
        self.nodes
            .iter()
            .position(|n| n.path.as_deref() == Some(path))
    }

    /// Placeholder tree copied from the Main window artboard.
    // placeholder: replaced by a real directory scan in milestone 2
    pub fn placeholder() -> Self {
        let mut t = Self::default();
        let node = |name: &str, kind: NodeKind, expanded: bool| TreeNode {
            name: name.into(),
            kind,
            path: None,
            detail: None,
            vcs: None,
            children: Vec::new(),
            expanded,
        };
        let root = t.add(
            None,
            TreeNode {
                detail: Some("~/dev/labyrinth-core".into()),
                ..node("labyrinth-core", NodeKind::Root, true)
            },
        );
        let src = t.add(Some(root), node("src", NodeKind::Dir, true));
        let pkg = t.add(Some(src), node("dev.daedalus.maze", NodeKind::Dir, true));
        t.add(Some(pkg), node("model", NodeKind::Dir, false));
        t.add(
            Some(pkg),
            TreeNode {
                vcs: Some(VcsBadge::Modified),
                ..node("ThreadSolver.kt", NodeKind::File, false)
            },
        );
        t.add(Some(pkg), node("MazeRenderer.kt", NodeKind::File, false));
        t.add(Some(pkg), node("Main.kt", NodeKind::File, false));
        t.add(Some(root), node("test", NodeKind::Dir, false));
        t.add(Some(root), node("resources", NodeKind::Dir, false));
        t.add(Some(root), node("build.gradle.kts", NodeKind::File, false));
        t.add(
            Some(root),
            node("External Libraries", NodeKind::Group, false),
        );
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visible_rows_respect_expansion() {
        let mut t = ProjectTree::placeholder();
        let rows = t.visible_rows();
        assert_eq!(t.node(rows[0].id).name, "labyrinth-core");
        assert_eq!(rows.len(), 11);
        assert_eq!(rows[4].depth, 3);
        // Collapse "src": its 5 descendants disappear.
        let src = rows[1].id;
        t.toggle(src);
        assert_eq!(t.visible_rows().len(), 6);
    }
}
