//! Local History (Alt+Shift+H): the kept versions of the active file. A
//! click compares a version with the current text (Diff window); Restore puts
//! it into the editor as one undo step.

use daedalus_core::history_state::HistoryAction;
use daedalus_core::welcome::relative_time;
use daedalus_core::{AppState, Command, CommandBus};
use egui::{Align2, Rect, ScrollArea, Sense, Ui, pos2, vec2};

use crate::theme;
use crate::widgets::{self, ButtonKind};

const ROW_H: f32 = 30.0;

/// "notes.txt · 4 versions" for the bottom panel header.
pub fn header(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    if let Some(path) = &state.history.path {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let n = state.history.revisions.len();
        let text = format!("{name}  ·  {n} version{}", if n == 1 { "" } else { "s" });
        widgets::text(ui, text, theme::ui_font(12.0), theme::text_secondary());
    }
    if widgets::link(ui, "Show for the active file").clicked() {
        bus.push(Command::History(HistoryAction::Show));
    }
}

fn empty(ui: &mut Ui, text: &str) {
    let r = ui.available_rect_before_wrap();
    ui.painter().text(
        r.center(),
        Align2::CENTER_CENTER,
        text,
        theme::ui_font(13.0),
        theme::text_dim(),
    );
}

pub fn body(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let h = &state.history;
    if !h.enabled() {
        empty(ui, "Local History is off in this window");
        return;
    }
    if h.path.is_none() {
        empty(
            ui,
            "Open a file and press Alt+Shift+H to list its earlier versions",
        );
        return;
    }
    if h.revisions.is_empty() {
        empty(
            ui,
            "No versions kept yet: they are taken on save and before refactorings",
        );
        return;
    }
    let now = daedalus_core::config::unix_now();
    ui.spacing_mut().item_spacing.y = 0.0;
    ScrollArea::vertical().auto_shrink(false).show_rows(
        ui,
        ROW_H,
        h.revisions.len(),
        |ui, range| {
            for rev in &h.revisions[range] {
                let (rect, resp) =
                    ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                let selected = h.selected == Some(rev.id);
                let p = ui.painter();
                if selected {
                    p.rect_filled(rect, 0.0, theme::selection());
                } else if resp.hovered() {
                    p.rect_filled(rect, 0.0, theme::hover());
                }
                let cy = rect.center().y;
                let secs = u64::try_from(rev.at_ms / 1000).unwrap_or(0);
                let when = relative_time(now, secs);
                let r = p.text(
                    pos2(rect.left() + 12.0, cy),
                    Align2::LEFT_CENTER,
                    if when.is_empty() { "—".into() } else { when },
                    theme::semibold(13.0),
                    theme::text_emphasis(),
                );
                p.text(
                    pos2(r.right().max(rect.left() + 120.0) + 10.0, cy),
                    Align2::LEFT_CENTER,
                    format!("{}  ·  {} bytes", rev.cause.label(), rev.bytes),
                    theme::ui_font(12.5),
                    theme::text_secondary(),
                );
                let button = Rect::from_min_size(
                    pos2(rect.right() - 96.0, rect.top() + 3.0),
                    vec2(84.0, ROW_H - 6.0),
                );
                let restore = ui
                    .put(button, |ui: &mut Ui| {
                        widgets::button(ui, ButtonKind::Secondary, "Restore")
                    })
                    .on_hover_text("Put this version into the editor (Ctrl+Z undoes it)");
                if restore.clicked() {
                    bus.push(Command::History(HistoryAction::Restore(rev.id)));
                } else if resp.clicked() {
                    bus.push(Command::History(HistoryAction::Compare(rev.id)));
                }
            }
        },
    );
}
