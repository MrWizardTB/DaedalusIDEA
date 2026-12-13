//! The Refactor dialog: Rename (Shift+F6 in the editor), Extract Variable
//! (Ctrl+Alt+V), Extract Function (Ctrl+Alt+M), Move (F6). Step one asks
//! for the name (Move: the destination file); step two shows the diff of every file the refactoring changes
//! (Enter or Refactor applies it, Back returns to the name).

use daedalus_core::refactor_state::{RefactorAction, RefactorKind, RefactorUi};
use daedalus_core::{AppState, Command, CommandBus};
use egui::{ScrollArea, Ui, vec2};

use crate::theme;
use crate::widgets::{self, ButtonKind};
use crate::windows::modal;

fn preview(ui: &mut Ui, r: &RefactorUi) {
    let font = theme::mono(12.0);
    ScrollArea::vertical()
        .id_salt("refactor_preview")
        .auto_shrink([false, false])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for f in &r.preview {
                ui.add_space(6.0);
                widgets::text(
                    ui,
                    format!(
                        "{}  ·  {} change{}",
                        f.label,
                        f.places,
                        if f.places == 1 { "" } else { "s" }
                    ),
                    theme::ui_font(12.0),
                    theme::text_emphasis(),
                );
                ui.add_space(4.0);
                for l in &f.lines {
                    let (bg, fg) = match l.mark {
                        '+' => (Some(theme::diff_added()), theme::text()),
                        '-' => (Some(theme::diff_deleted()), theme::text()),
                        '…' => (None, theme::text_dim()),
                        _ => (None, theme::text_secondary()),
                    };
                    let line = if l.mark == '…' {
                        "  ⋯".to_owned()
                    } else {
                        format!("{} {}", l.mark, l.text.replace('\t', "    "))
                    };
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), 18.0),
                        egui::Sense::hover(),
                    );
                    if let Some(bg) = bg {
                        ui.painter().rect_filled(rect, 0.0, bg);
                    }
                    ui.painter().text(
                        rect.left_center() + vec2(6.0, 0.0),
                        egui::Align2::LEFT_CENTER,
                        line,
                        font.clone(),
                        fg,
                    );
                }
            }
        });
}

/// The dialog, while a refactoring is open.
pub fn show(ctx: &egui::Context, state: &AppState, bus: &mut CommandBus) {
    let Some(r) = &state.refactor else { return };
    let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
    let cmds = std::cell::RefCell::new(Vec::new());
    let push = |c: RefactorAction| cmds.borrow_mut().push(Command::Refactor(c));
    let previewing = r.plan.is_some();
    let size = if previewing {
        vec2(760.0, 560.0)
    } else {
        vec2(460.0, 236.0)
    };
    let res = modal::show(
        ctx,
        "refactor_dialog",
        r.kind.title(),
        size,
        |ui| {
            modal::padded(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let subject = format!("{}: {}", r.kind.title(), r.subject);
                widgets::text(ui, subject, theme::ui_font(12.0), theme::text_dim());
                if let Some(plan) = &r.plan {
                    let mut notes = plan.notes.clone();
                    if plan.heuristic && notes.is_empty() {
                        notes.push("Matched by name: review every change".into());
                    }
                    for n in notes {
                        widgets::text(ui, n, theme::ui_font(12.0), theme::warning());
                    }
                    preview(ui, r);
                    return;
                }
                ui.add_space(4.0);
                let moving = r.kind == RefactorKind::Move;
                widgets::field_label(
                    ui,
                    if moving {
                        "To file (relative to the project; it must exist)"
                    } else {
                        "New name"
                    },
                );
                let w = ui.available_width();
                let (v, resp) = widgets::text_input_sized(
                    ui,
                    "refactor_name",
                    &r.name,
                    vec2(w, 30.0),
                    "",
                    false,
                    r.error.is_some(),
                );
                if !resp.has_focus() && ui.memory(|m| m.focused().is_none()) {
                    resp.request_focus();
                    if let Some(mut ts) = egui::TextEdit::load_state(ui.ctx(), resp.id) {
                        ts.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                            // Move: caret after the folder, ready to type the file.
                            egui::text::CCursor::new(if moving {
                                r.name.chars().count()
                            } else {
                                0
                            }),
                            egui::text::CCursor::new(r.name.chars().count()),
                        )));
                        ts.store(ui.ctx(), resp.id);
                    }
                }
                if let Some(v) = v {
                    push(RefactorAction::Input(v));
                }
                if let Some(e) = &r.error {
                    widgets::text(ui, e, theme::ui_font(12.0), theme::error());
                }
            });
        },
        |ui| {
            if previewing {
                if widgets::button(ui, ButtonKind::Accent, "Refactor").clicked() {
                    push(RefactorAction::Apply);
                }
                if widgets::button(ui, ButtonKind::Secondary, "Back").clicked() {
                    push(RefactorAction::Back);
                }
            } else if widgets::button(ui, ButtonKind::Accent, "Preview").clicked() {
                push(RefactorAction::Preview);
            }
            if widgets::button(ui, ButtonKind::Secondary, "Cancel").clicked() {
                push(RefactorAction::Cancel);
            }
        },
    );
    if enter {
        push(if previewing {
            RefactorAction::Apply
        } else {
            RefactorAction::Preview
        });
    }
    if res.dismissed {
        push(RefactorAction::Cancel);
    }
    for c in cmds.into_inner() {
        bus.push(c);
    }
}
