//! The education edition (Daedalus Academy) is learning only: the
//! professional tools can't be opened or run, whatever sends the command.
//! In every other edition they all stay. CI runs this per edition.

use daedalus_core::settings::SettingsPage;
use daedalus_core::{AppState, Command, DebugAction, WindowId, edition};

const GATED: [WindowId; 14] = [
    WindowId::VersionControl,
    WindowId::Diff,
    WindowId::Debugger,
    WindowId::Profiler,
    WindowId::Terminal,
    WindowId::LocalHistory,
    WindowId::Bookmarks,
    WindowId::Structure,
    WindowId::Usages,
    WindowId::RunConfigurations,
    WindowId::ProjectStructure,
    WindowId::Plugins,
    WindowId::NewProject,
    WindowId::Ai,
];

#[test]
fn professional_tools_follow_the_edition() {
    let edu = edition::is_edu();
    assert_eq!(
        edu,
        edition::current().is_some_and(|e| e.slug == "academy"),
        "only Daedalus Academy is the education edition"
    );
    for w in GATED {
        assert_eq!(w.in_edition(), !edu, "{w:?}");
    }
    for c in [
        Command::NewProject,
        Command::OpenProjectDialog,
        Command::Debug(DebugAction::Start),
        Command::TestProject,
    ] {
        assert_eq!(c.in_edition(), !edu, "{c:?}");
    }
    // Learning needs these in every edition.
    for w in [
        WindowId::Project,
        WindowId::Run,
        WindowId::Problems,
        WindowId::Settings,
    ] {
        assert!(w.in_edition(), "{w:?}");
    }
    assert!(Command::RunCurrentFile.in_edition());
    assert_eq!(SettingsPage::VersionControl.in_edition(), !edu);
    assert_eq!(SettingsPage::Ai.in_edition(), !edu);
    assert_eq!(
        Command::Ai(daedalus_core::ai_state::AiAction::Ask).in_edition(),
        !edu
    );
    assert!(SettingsPage::Toolchains.in_edition());
}

#[test]
fn gated_windows_cannot_be_opened() {
    if !edition::is_edu() {
        return;
    }
    let mut s = AppState::default();
    for w in GATED {
        s.apply(Command::ShowWindow(w));
        s.apply(Command::ToggleWindow(w));
        assert!(!s.is_window_open(w), "{w:?} opened");
    }
    s.apply(Command::ShowSettingsPage(SettingsPage::VersionControl));
    assert_eq!(s.settings.page, SettingsPage::default());
    let found = s.search_candidates();
    assert!(
        !found.iter().any(|c| c.label.contains("Version Control")),
        "Search Everywhere offers a gated settings page"
    );
}
