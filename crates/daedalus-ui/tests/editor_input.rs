//! Headless check that keyboard input in the editor reaches the command bus
//! and that applying those commands edits the buffer.

use daedalus_core::state::EditorTab;
use daedalus_core::{AppState, Command, CommandBus, EditorAction, TextBuffer};
use egui::{Event, Key, Modifiers, RawInput, Rect, pos2, vec2};

fn run(ctx: &egui::Context, state: &mut AppState, events: Vec<Event>) -> Vec<Command> {
    let mut bus = CommandBus::new();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1440.0, 900.0))),
        events,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| daedalus_ui::show(ui, state, &mut bus));
    out.textures_delta.clear();
    let cmds: Vec<Command> = bus.drain().collect();
    for c in cmds.clone() {
        state.apply(c);
    }
    cmds
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn typing_in_the_editor_edits_the_buffer() {
    let mut state = AppState::default();
    state.open_tab(EditorTab::new(
        "a.rs",
        None,
        TextBuffer::from_text("fn main() {}\n"),
    ));
    let ctx = egui::Context::default();
    daedalus_ui::theme::install(&ctx);

    // First frames: the editor grabs focus because nothing else has it.
    run(&ctx, &mut state, vec![]);
    run(&ctx, &mut state, vec![]);

    let cmds = run(
        &ctx,
        &mut state,
        vec![key(Key::End), Event::Text("// hi".into()), key(Key::Enter)],
    );
    assert!(
        cmds.contains(&Command::Edit(EditorAction::Insert("// hi".into()))),
        "{cmds:?}"
    );
    assert_eq!(
        state.active_tab().unwrap().buffer.rope().to_string(),
        "fn main() {}// hi\n\n"
    );
    let cmds = run(&ctx, &mut state, vec![Event::Paste("x".into())]);
    assert_eq!(cmds, vec![Command::Paste("x".into())]);
}

/// Alt+Enter lists the intentions at the caret; arrows pick one, Enter
/// applies it, Ctrl+W extends the selection by syntax.
#[test]
fn alt_enter_and_extend_selection() {
    let src = "fn f() { if a < b {} }\n";
    let mut state = AppState::default();
    let mut tab = EditorTab::new("a.rs", None, TextBuffer::from_text(src));
    tab.buffer.set_cursor(src.find('<').unwrap(), false);
    if tab.syntax.is_none() {
        return; // this edition has no Rust grammar
    }
    state.open_tab(tab);
    let ctx = egui::Context::default();
    daedalus_ui::theme::install(&ctx);
    run(&ctx, &mut state, vec![]);
    run(&ctx, &mut state, vec![]);

    let with = |k: Key, modifiers: Modifiers| Event::Key {
        key: k,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    };
    run(&ctx, &mut state, vec![with(Key::Enter, Modifiers::ALT)]);
    let popup = state.intentions.clone().expect("Alt+Enter opens the list");
    assert_eq!(popup.items[0].id, "flip-comparison");
    run(&ctx, &mut state, vec![key(Key::ArrowDown)]);
    run(&ctx, &mut state, vec![key(Key::Enter)]);
    assert_eq!(
        state.active_tab().unwrap().buffer.rope().to_string(),
        "fn f() { if a >= b {} }\n",
        "the second intention (negate) was applied, and Enter typed nothing"
    );

    // Menu shortcuts are dispatched by the app shell: check the bindings.
    let chord = |c: &Command| {
        daedalus_ui::actions::all_actions()
            .into_iter()
            .find(|a| &a.command == c)
            .and_then(|a| a.shortcut)
    };
    let ks = |m, k| Some(egui::KeyboardShortcut::new(m, k));
    assert_eq!(
        chord(&Command::Edit(EditorAction::ExtendSelection)),
        ks(Modifiers::COMMAND, Key::W)
    );
    assert_eq!(
        chord(&Command::Edit(EditorAction::ShrinkSelection)),
        ks(Modifiers::COMMAND | Modifiers::SHIFT, Key::W)
    );
    assert_eq!(
        chord(&Command::CloseActiveTab),
        ks(Modifiers::COMMAND, Key::F4)
    );
}
