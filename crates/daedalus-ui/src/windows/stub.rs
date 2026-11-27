//! Placeholder views for windows whose real implementation lands in a later
//! milestone. Each shows the window's title, its artboard size and the
//! milestone that wires it.
// placeholder: every use of this module is replaced by a real window file by milestone 8

use daedalus_core::{Command, CommandBus, WindowId};
use egui::{Align, Align2, Frame, Layout, Margin, Sense, Stroke, Ui, pos2, vec2};

use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets::{self, ButtonKind};

/// Artboard size of each dialog/overlay, used as its preferred size.
pub fn artboard_size(w: WindowId) -> egui::Vec2 {
    use WindowId::*;
    match w {
        NewProject => vec2(1000.0, 720.0),
        Settings => vec2(960.0, 640.0),
        RunConfigurations => vec2(960.0, 600.0),
        ProjectStructure => vec2(1000.0, 640.0),
        SearchEverywhere => vec2(1000.0, 640.0),
        Plugins => vec2(1280.0, 800.0),
        Diff => vec2(1280.0, 600.0),
        _ => vec2(960.0, 640.0),
    }
}

fn message(w: WindowId) -> String {
    format!("placeholder: wired in milestone {}", w.milestone())
}

/// A docked tool window with header (left/right placements).
pub fn tool_window(ui: &mut Ui, w: WindowId, bus: &mut CommandBus) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        w.title().to_uppercase(),
        theme::semibold(12.0),
        theme::TEXT_SECONDARY,
    );
    let close =
        egui::Rect::from_center_size(pos2(rect.right() - 18.0, rect.center().y), vec2(20.0, 20.0));
    let resp = ui.interact(close, ui.scope_id().with(("close_tool", w)), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(close, 3.0, theme::HOVER);
    }
    icons::paint(
        ui.painter(),
        close.shrink(4.0),
        Icon::Minimize,
        theme::TEXT_SECONDARY,
    );
    if resp.on_hover_text("Hide").clicked() {
        bus.push(Command::CloseWindow(w));
    }
    tool_body(ui, w);
}

/// Body text for an unimplemented tool window.
pub fn tool_body(ui: &mut Ui, w: WindowId) {
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    ui.painter().text(
        rect.center() - vec2(0.0, 10.0),
        Align2::CENTER_CENTER,
        w.title(),
        theme::semibold(14.0),
        theme::TEXT_EMPHASIS,
    );
    ui.painter().text(
        rect.center() + vec2(0.0, 12.0),
        Align2::CENTER_CENTER,
        message(w),
        theme::mono(12.0),
        theme::TEXT_DIM,
    );
}

/// Modal dialog stub sized like its artboard (clamped to the screen).
pub fn dialog(ctx: &egui::Context, w: WindowId, bus: &mut CommandBus) {
    let screen = ctx.content_rect();
    let size = artboard_size(w).min(screen.size() - vec2(48.0, 48.0));
    let modal = egui::Modal::new(egui::Id::unique(("dialog", w)))
        .backdrop_color(egui::Color32::from_black_alpha(120))
        .frame(
            Frame::new()
                .fill(theme::BG_BAR)
                .stroke(Stroke::new(1.0, theme::BORDER))
                .corner_radius(8)
                .shadow(ctx.global_style().visuals.window_shadow),
        )
        .show(ctx, |ui| {
            ui.set_min_size(size);
            ui.set_max_size(size);
            dialog_body(ui, w, bus);
        });
    if modal.should_close() {
        bus.push(Command::CloseWindow(w));
    }
}

fn dialog_body(ui: &mut Ui, w: WindowId, bus: &mut CommandBus) {
    // Title row (42 px, as in the Settings artboard).
    let (title, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
    ui.painter().text(
        pos2(title.left() + 16.0, title.center().y),
        Align2::LEFT_CENTER,
        w.title(),
        theme::semibold(14.0),
        theme::TEXT_EMPHASIS,
    );
    ui.painter().hline(
        title.x_range(),
        title.bottom() - 0.5,
        Stroke::new(1.0, theme::BORDER),
    );
    let close = egui::Rect::from_center_size(
        pos2(title.right() - 20.0, title.center().y),
        vec2(22.0, 22.0),
    );
    let resp = ui.interact(close, ui.scope_id().with("x"), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(close, 4.0, theme::HOVER);
    }
    icons::paint(
        ui.painter(),
        close.shrink(4.0),
        Icon::Close,
        theme::TEXT_SECONDARY,
    );
    if resp.clicked() {
        bus.push(Command::CloseWindow(w));
    }

    let footer_h = 56.0;
    let body_h = ui.available_height() - footer_h;
    let (body, _) = ui.allocate_exact_size(vec2(ui.available_width(), body_h), Sense::hover());
    ui.painter().text(
        body.center(),
        Align2::CENTER_CENTER,
        message(w),
        theme::mono(13.0),
        theme::TEXT_DIM,
    );
    Frame::new()
        .inner_margin(Margin::symmetric(16, 13))
        .show(ui, |ui| {
            ui.painter().hline(
                ui.max_rect().x_range(),
                ui.max_rect().top() - 13.0,
                Stroke::new(1.0, theme::BORDER),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::button(ui, ButtonKind::Secondary, "Close").clicked() {
                    bus.push(Command::CloseWindow(w));
                }
            });
        });
}

/// Full-screen stub (Welcome).
pub fn screen(ui: &mut Ui, w: WindowId, bus: &mut CommandBus) {
    egui::CentralPanel::no_frame().show(ui, |ui| {
        let rect = ui.max_rect();
        ui.painter().rect_filled(rect, 0.0, theme::BG_EDITOR);
        ui.painter().text(
            rect.center() - vec2(0.0, 30.0),
            Align2::CENTER_CENTER,
            "daedalusIDEA",
            theme::semibold(20.0),
            theme::TEXT_EMPHASIS,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            message(w),
            theme::mono(13.0),
            theme::TEXT_DIM,
        );
        let btn = egui::Rect::from_center_size(rect.center() + vec2(0.0, 40.0), vec2(180.0, 36.0));
        let mut b = ui.new_child(egui::UiBuilder::new().max_rect(btn));
        if widgets::button_sized(
            &mut b,
            ButtonKind::Accent,
            "Back to project",
            Some(180.0),
            36.0,
        )
        .clicked()
        {
            bus.push(Command::CloseWindow(w));
        }
    });
}
