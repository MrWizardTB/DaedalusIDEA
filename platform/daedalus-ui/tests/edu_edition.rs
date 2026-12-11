//! Daedalus Academy (the education edition): menus, shortcuts and Search
//! Everywhere offer none of the professional tools. Run with
//! `--no-default-features --features academy,daedalus-core/edition-academy`;
//! in other builds it checks that nothing was removed.

use daedalus_core::{Command, WindowId, edition};
use daedalus_ui::actions::{all_actions, keymap, menu_bar};

#[test]
fn menus_and_keys_offer_only_this_editions_tools() {
    let edu = edition::is_edu();
    let names: Vec<&str> = menu_bar().iter().map(|(n, _)| *n).collect();
    assert_eq!(names.contains(&"Git"), !edu, "{names:?}");
    assert_eq!(names.contains(&"Build"), !edu, "{names:?}");
    assert!(names.contains(&"Run") && names.contains(&"Help"));
    for a in all_actions() {
        assert!(a.command.in_edition(), "menu offers {}", a.label);
    }
    for (_, c) in keymap() {
        assert!(c.in_edition(), "a shortcut runs {c:?}");
    }
    let actions = all_actions();
    assert!(actions.iter().any(|a| a.command == Command::RunCurrentFile));
    assert_eq!(
        actions
            .iter()
            .any(|a| a.command == Command::ShowWindow(WindowId::Terminal)),
        !edu
    );
    // The AI assistant is a professional tool: not in Daedalus Academy.
    assert_eq!(
        actions
            .iter()
            .any(|a| a.command == Command::ShowWindow(WindowId::Ai)),
        !edu
    );
}
