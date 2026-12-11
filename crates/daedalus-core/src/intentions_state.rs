//! Alt+Enter: the intentions at the caret (`daedalus-intentions`), as a
//! popup beside it. Applying one is a single undo step.

use std::path::PathBuf;

pub use daedalus_intentions::Intention;

use crate::state::AppState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntentionAction {
    /// List the intentions at the caret of the active editor.
    Open,
    /// Move the highlight.
    Nav(i32),
    /// Apply one (`None`: the highlighted one).
    Apply(Option<usize>),
    Cancel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntentionsPopup {
    pub items: Vec<Intention>,
    pub selected: usize,
    pub path: Option<PathBuf>,
    /// Buffer version they were computed for; any edit makes them stale.
    pub version: u64,
}

impl AppState {
    pub(crate) fn intention_action(&mut self, action: IntentionAction) {
        match action {
            IntentionAction::Open => self.open_intentions(),
            IntentionAction::Nav(d) => {
                if let Some(p) = &mut self.intentions {
                    let n = p.items.len() as i32;
                    p.selected = (p.selected as i32 + d).rem_euclid(n.max(1)) as usize;
                }
            }
            IntentionAction::Apply(i) => self.apply_intention(i),
            IntentionAction::Cancel => self.intentions = None,
        }
    }

    fn open_intentions(&mut self) {
        self.intentions = None;
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        tab.sync_syntax();
        let intentions = match tab.syntax.as_ref().and_then(|s| s.tree()) {
            Some(tree) => daedalus_intentions::available(&daedalus_intentions::Context {
                language: tab.language,
                tree,
                rope: tab.buffer.rope(),
                cursor: tab.buffer.cursor(),
            }),
            None => Vec::new(),
        };
        // Quick fixes of the inspections at the caret come first.
        let mut items = self.quick_fixes();
        items.extend(intentions);
        if items.is_empty() {
            self.report("No intentions at the caret", false);
            return;
        }
        let Some(tab) = self.active_tab() else {
            return;
        };
        let (path, version) = (tab.path.clone(), tab.buffer.version());
        self.intentions = Some(IntentionsPopup {
            items,
            selected: 0,
            path,
            version,
        });
    }

    fn apply_intention(&mut self, index: Option<usize>) {
        let Some(popup) = self.intentions.take() else {
            return;
        };
        let Some(item) = popup.items.get(index.unwrap_or(popup.selected)).cloned() else {
            return;
        };
        let Some(tab) = self.active_tab_mut() else {
            return;
        };
        if tab.path != popup.path || tab.buffer.version() != popup.version {
            self.report("The text changed: press Alt+Enter again", true);
            return;
        }
        tab.buffer.replace_ranges(item.edits.clone());
        if let Some(sel) = item.select {
            tab.buffer.set_cursor(sel.start, false);
            tab.buffer.set_cursor(sel.end, true);
        }
        tab.sync_syntax();
        self.report(item.title, false);
    }
}

#[cfg(test)]
mod tests {
    use crate::{AppState, Command, TextBuffer};

    use super::*;

    fn rust_tab(s: &mut AppState, text: &str, cursor: usize) {
        let mut tab = crate::state::EditorTab::new("main.rs", None, TextBuffer::from_text(text));
        tab.buffer.set_cursor(cursor, false);
        s.editors.push(tab);
        s.active_editor = Some(s.editors.len() - 1);
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-rust"),
        ignore = "needs grammars not in this edition: rust"
    )]
    fn open_navigate_apply_undo() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        let src = "fn f() { if a < b {} }\n";
        rust_tab(&mut s, src, src.find('<').unwrap());
        s.apply(Command::Intentions(IntentionAction::Open));
        let p = s.intentions.clone().expect("popup");
        let ids: Vec<&str> = p.items.iter().map(|i| i.id).collect();
        assert_eq!(&ids[..2], ["flip-comparison", "negate-comparison"]);
        s.apply(Command::Intentions(IntentionAction::Nav(1)));
        s.apply(Command::Intentions(IntentionAction::Apply(None)));
        assert!(s.intentions.is_none());
        let text = |s: &AppState| s.active_tab().unwrap().buffer.rope().to_string();
        assert_eq!(text(&s), "fn f() { if a >= b {} }\n");
        s.apply(Command::Edit(crate::EditorAction::Undo));
        assert_eq!(text(&s), src, "one undo step");

        // An edit closes the list; nothing is applied afterwards.
        s.apply(Command::Intentions(IntentionAction::Open));
        assert!(s.intentions.is_some());
        s.apply(Command::Edit(crate::EditorAction::Insert(" ".into())));
        assert!(s.intentions.is_none());
        s.apply(Command::Intentions(IntentionAction::Apply(Some(0))));
        assert_eq!(text(&s), "fn f() { if a  < b {} }\n");
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-rust"),
        ignore = "needs grammars not in this edition: rust"
    )]
    fn quick_fixes_come_first_and_apply_in_one_step() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        let src = "use a::b;\nuse a::b;\nfn f() {}\n";
        rust_tab(&mut s, src, src.rfind("use").unwrap() + 1);
        s.apply(Command::Intentions(IntentionAction::Open));
        let p = s.intentions.clone().expect("popup");
        assert_eq!(p.items[0].id, "duplicate-import");
        s.apply(Command::Intentions(IntentionAction::Apply(Some(0))));
        let text = |s: &AppState| s.active_tab().unwrap().buffer.rope().to_string();
        assert_eq!(text(&s), "use a::b;\nfn f() {}\n");
        s.apply(Command::Edit(crate::EditorAction::Undo));
        assert_eq!(text(&s), src);
    }

    #[test]
    fn nothing_here() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        rust_tab(&mut s, "// just a comment\n", 3);
        s.apply(Command::Intentions(IntentionAction::Open));
        assert!(s.intentions.is_none());
    }
}
