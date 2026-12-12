//! REPL tool window: pick ghci, iex, utop or clj, press Start, then type in
//! it or send the editor's selection (Send Selection, Alt+Shift+Enter).
//! The session is drawn like a Terminal tab.

use daedalus_core::repl_state::{ReplAction, ReplKind};
use daedalus_core::{AppState, Command, CommandBus};
use egui::{Align2, Sense, Ui, vec2};

use super::terminal;
use crate::theme;
use crate::widgets::{self, ButtonKind};

/// Picker and Start / Stop / Send for the bottom panel header.
pub fn header(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let lang = state.active_tab().map(|t| t.language);
    let current = state.repl.kind(lang);
    let running = state.repl.running();
    ui.add_enabled_ui(!running, |ui| {
        egui::ComboBox::from_id_salt("repl_kind")
            .selected_text(current.map_or("No REPL", ReplKind::title))
            .show_ui(ui, |ui| {
                for k in ReplKind::offered() {
                    if ui.selectable_label(Some(k) == current, k.title()).clicked() {
                        bus.push(Command::Repl(ReplAction::Select(k)));
                    }
                }
            });
    });
    if running {
        if widgets::button(ui, ButtonKind::Secondary, "Stop").clicked() {
            bus.push(Command::Repl(ReplAction::Stop));
        }
    } else if ui
        .add_enabled(current.is_some(), egui::Button::new("Start"))
        .on_hover_text("Start the REPL (nothing runs before this)")
        .clicked()
    {
        bus.push(Command::Repl(ReplAction::Start));
    }
    if ui
        .add_enabled(running, egui::Button::new("Send Selection"))
        .on_hover_text("Send the selection, or the caret line (Alt+Shift+Enter)")
        .clicked()
    {
        bus.push(Command::Repl(ReplAction::SendSelection));
    }
}

pub fn body(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    match &state.repl.session {
        Some(s) => {
            terminal::session_view(ui, s, terminal::repl_focus_id(), bus);
            if let Some(msg) = &s.exited {
                let area = ui.min_rect();
                ui.painter().text(
                    area.left_bottom() + vec2(14.0, -8.0),
                    Align2::LEFT_BOTTOM,
                    format!("[{msg}]  Press Start for a new session."),
                    theme::mono(12.0),
                    theme::text_dim(),
                );
            }
        }
        None => {
            let rect = ui.available_rect_before_wrap();
            ui.allocate_rect(rect, Sense::hover());
            let lang = state.active_tab().map(|t| t.language);
            let text = match state.repl.kind(lang) {
                Some(k) => format!(
                    "{} is not running. Press Start to run `{}`.",
                    k.title(),
                    k.program()
                ),
                None => "No REPL for this edition's languages.".to_owned(),
            };
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                text,
                theme::ui_font(13.0),
                theme::text_secondary(),
            );
        }
    }
}
