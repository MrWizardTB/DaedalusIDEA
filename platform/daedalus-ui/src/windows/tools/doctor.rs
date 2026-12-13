//! Doctor (Help › Doctor…): the tools this edition needs, which were found
//! (path and version), and a copyable command for each missing one.

use daedalus_core::doctor::ToolStatus;
use daedalus_core::{AppState, Command, CommandBus, WindowId};
use egui::{Align, Layout, ScrollArea, Ui, vec2};

use crate::theme;
use crate::widgets::{self, ButtonKind};
use crate::windows::modal;

pub fn show(ctx: &egui::Context, state: &AppState, bus: &mut CommandBus) {
    let mut cmds = Vec::new();
    let doctor = &state.doctor;
    let r = modal::show(
        ctx,
        "doctor",
        "Doctor",
        vec2(760.0, 560.0),
        |ui| {
            modal::padded(ui, |ui| {
                widgets::text(
                    ui,
                    format!(
                        "Tools {} uses to build and run code. Nothing is downloaded or installed for you: copy a command to install what is missing.",
                        daedalus_core::edition::product_name()
                    ),
                    theme::ui_font(12.0),
                    theme::text_secondary(),
                );
                ui.add_space(10.0);
                let Some(tools) = &doctor.tools else {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        widgets::text(
                            ui,
                            "Checking tools…",
                            theme::ui_font(13.0),
                            theme::text_secondary(),
                        );
                    });
                    return;
                };
                ScrollArea::vertical()
                    .id_salt("doctor_tools")
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        for t in tools {
                            tool_row(ui, t);
                            ui.separator();
                        }
                    });
            });
        },
        |ui| {
            if widgets::button(ui, ButtonKind::Secondary, "Close").clicked() {
                cmds.push(Command::CloseWindow(WindowId::Doctor));
            }
            let busy = doctor.probing;
            if ui
                .add_enabled_ui(!busy, |ui| {
                    widgets::button(ui, ButtonKind::Secondary, "Check Again")
                })
                .inner
                .clicked()
            {
                cmds.push(Command::ProbeToolchains);
            }
            if busy {
                ui.spinner();
            }
        },
    );
    if r.dismissed {
        cmds.push(Command::CloseWindow(WindowId::Doctor));
    }
    for c in cmds {
        bus.push(c);
    }
}

fn tool_row(ui: &mut Ui, t: &ToolStatus) {
    ui.horizontal(|ui| {
        let (mark, color) = if t.found {
            ("✓", theme::success())
        } else if t.required {
            ("✗", theme::error())
        } else {
            ("–", theme::text_dim())
        };
        widgets::text(ui, mark, theme::semibold(14.0), color);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                widgets::text(ui, t.tool, theme::semibold(13.0), theme::text_emphasis());
                widgets::text(
                    ui,
                    if t.required { "needed" } else { "optional" },
                    theme::ui_font(11.0),
                    theme::text_dim(),
                );
            });
            if t.found {
                let version = if t.version.is_empty() {
                    "installed".to_owned()
                } else {
                    t.version.clone()
                };
                let r = widgets::text(ui, version, theme::mono(11.0), theme::text_secondary());
                if let Some(p) = &t.path {
                    r.on_hover_text(p.display().to_string());
                }
            } else {
                ui.horizontal(|ui| {
                    widgets::text(ui, &t.fix_hint, theme::mono(11.0), theme::text_secondary());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::button_sized(ui, ButtonKind::Secondary, "Copy", None, 22.0)
                            .on_hover_text("Copy the install command")
                            .clicked()
                        {
                            ui.ctx().copy_text(t.fix_hint.clone());
                        }
                    });
                });
            }
        });
    });
}
