//! Small reusable widgets styled to the artboards.

use egui::{
    Align2, Color32, CornerRadius, FontId, Response, Sense, Stroke, StrokeKind, Ui, Vec2, vec2,
};

use crate::icons::{self, Icon};
use crate::theme;

/// Frameless square icon button (toolbar / tool strip).
pub fn icon_button(ui: &mut Ui, icon: Icon, color: Color32, tooltip: &str) -> Response {
    icon_toggle(ui, icon, color, false, tooltip, vec2(28.0, 26.0))
}

/// Icon button with a selected state (tool strip). Selected shows the button fill.
pub fn icon_toggle(
    ui: &mut Ui,
    icon: Icon,
    color: Color32,
    selected: bool,
    tooltip: &str,
    size: Vec2,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let bg = if selected {
            theme::BG_BUTTON
        } else if resp.hovered() {
            theme::HOVER
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 4.0, bg);
        icons::paint(
            ui.painter(),
            icons::icon_rect(rect.center(), 16.0),
            icon,
            color,
        );
    }
    resp.on_hover_text(tooltip)
}

/// Rounded pill on the title bar: `● labyrinth-core v`.
pub fn pill(ui: &mut Ui, text: &str, lead: Option<PillLead>, min_width: f32) -> Response {
    let font = theme::ui_font(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), font, theme::TEXT_EMPHASIS);
    let lead_w = if lead.is_some() { 14.0 } else { 0.0 };
    let w = (10.0 + lead_w + galley.size().x + 8.0 + 10.0 + 10.0).max(min_width);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fill = if resp.hovered() {
            theme::BORDER_BUTTON
        } else {
            theme::BG_BUTTON
        };
        p.rect_filled(rect, 5.0, fill);
        let mut x = rect.left() + 10.0;
        let cy = rect.center().y;
        match lead {
            Some(PillLead::Dot(c)) => {
                p.circle_filled(egui::pos2(x + 4.0, cy), 4.0, c);
            }
            Some(PillLead::Play(c)) => {
                let pts = vec![
                    egui::pos2(x, cy - 4.5),
                    egui::pos2(x + 9.0, cy),
                    egui::pos2(x, cy + 4.5),
                ];
                p.add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
            }
            None => {}
        }
        x += lead_w;
        p.galley(
            egui::pos2(x, cy - galley.size().y / 2.0),
            galley,
            theme::TEXT_EMPHASIS,
        );
        icons::paint(
            p,
            icons::icon_rect(egui::pos2(rect.right() - 14.0, cy), 12.0),
            Icon::ChevronDown,
            theme::TEXT_DIM,
        );
    }
    resp
}

#[derive(Clone, Copy)]
pub enum PillLead {
    Dot(Color32),
    Play(Color32),
}

/// Button variants from the dialogs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// Bronze fill, dark text (Next, Create, Apply, New Project).
    Accent,
    /// Blue fill, white text (OK).
    Primary,
    /// Grey fill with border (Cancel, Back, Open).
    Secondary,
}

pub fn button(ui: &mut Ui, kind: ButtonKind, text: &str) -> Response {
    button_sized(ui, kind, text, None, 30.0)
}

/// `width: None` sizes the button to its label.
pub fn button_sized(
    ui: &mut Ui,
    kind: ButtonKind,
    text: &str,
    width: Option<f32>,
    height: f32,
) -> Response {
    let font = match kind {
        ButtonKind::Secondary => theme::ui_font(13.0),
        _ => theme::semibold(13.0),
    };
    let (fill, fg, stroke) = match kind {
        ButtonKind::Accent => (theme::ACCENT, theme::BG_EDITOR, Stroke::NONE),
        ButtonKind::Primary => (theme::PRIMARY_BLUE, Color32::WHITE, Stroke::NONE),
        ButtonKind::Secondary => (
            theme::BG_BUTTON,
            theme::TEXT_EMPHASIS,
            Stroke::new(1.0, theme::BORDER_BUTTON),
        ),
    };
    let galley = ui.painter().layout_no_wrap(text.into(), font, fg);
    let w = width.unwrap_or(galley.size().x + 32.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, height), Sense::click());
    if ui.is_rect_visible(rect) {
        let (fill, fg) = if ui.is_enabled() {
            (fill, fg)
        } else {
            (fill.gamma_multiply(0.45), fg.gamma_multiply(0.6))
        };
        let fill = if resp.is_pointer_button_down_on() {
            fill.gamma_multiply(0.85)
        } else if resp.hovered() {
            fill.gamma_multiply(1.12)
        } else {
            fill
        };
        let p = ui.painter();
        p.rect(rect, 4.0, fill, stroke, StrokeKind::Inside);
        let pos = if width.is_some() && kind == ButtonKind::Accent && w > 200.0 {
            egui::pos2(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0)
        } else {
            rect.center() - galley.size() / 2.0
        };
        p.galley(pos, galley, fg);
    }
    resp
}

/// Text label rotated 90° clockwise (right tool strip).
pub fn vertical_label(ui: &mut Ui, text: &str, selected: bool) -> Response {
    let font = theme::ui_font(12.0);
    let color = if selected {
        theme::TEXT_EMPHASIS
    } else {
        theme::ICON
    };
    let galley = ui.painter().layout_no_wrap(text.into(), font, color);
    let size = vec2(26.0, galley.size().x + 16.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        if selected || resp.hovered() {
            let bg = if selected {
                theme::BG_BUTTON
            } else {
                theme::HOVER
            };
            ui.painter().rect_filled(rect, 4.0, bg);
        }
        // Rotated text pivots around its top-left corner.
        let pos = egui::pos2(rect.center().x + galley.size().y / 2.0, rect.top() + 8.0);
        ui.painter().add(
            egui::epaint::TextShape::new(pos, galley, color)
                .with_angle(std::f32::consts::FRAC_PI_2),
        );
    }
    resp
}

/// A clickable text tab in a tool-window header ("Run", "Problems").
pub fn header_tab(ui: &mut Ui, text: &str, active: bool) -> Response {
    let (font, color) = if active {
        (theme::semibold(12.0), theme::ACCENT)
    } else {
        (theme::ui_font(12.0), theme::TEXT_SECONDARY)
    };
    let galley = ui.painter().layout_no_wrap(text.into(), font, color);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(4.0, 10.0), Sense::click());
    let color = if resp.hovered() && !active {
        theme::TEXT_EMPHASIS
    } else {
        color
    };
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    resp
}

/// Small rounded chip ("MazeApp" next to the Run tab).
pub fn chip(ui: &mut Ui, text: &str) -> Response {
    let font = theme::ui_font(12.0);
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), font, theme::TEXT_EMPHASIS);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(16.0, 4.0), Sense::hover());
    ui.painter().rect_filled(rect, 4.0, theme::BG_BUTTON);
    ui.painter().galley(
        rect.center() - galley.size() / 2.0,
        galley,
        theme::TEXT_EMPHASIS,
    );
    resp
}

/// Coloured text without allocating a full `RichText` chain at call sites.
pub fn text(ui: &mut Ui, s: impl Into<String>, font: FontId, color: Color32) -> Response {
    ui.add(
        egui::Label::new(egui::RichText::new(s).font(font).color(color))
            .selectable(false)
            .wrap_mode(egui::TextWrapMode::Extend),
    )
}

/// Paint a horizontal hairline across `ui`'s full width at its cursor.
pub fn hairline(ui: &mut Ui) {
    let r = ui.available_rect_before_wrap();
    ui.painter()
        .hline(r.x_range(), r.top(), Stroke::new(1.0, theme::BORDER));
}

/// Draw `text` at `pos` (used inside custom-painted rows).
pub fn paint_text(
    ui: &Ui,
    pos: egui::Pos2,
    anchor: Align2,
    text: &str,
    font: FontId,
    color: Color32,
) -> egui::Rect {
    ui.painter().text(pos, anchor, text, font, color)
}

pub fn corner(r: u8) -> CornerRadius {
    CornerRadius::same(r)
}

/// Square 14 px checkbox with label (accent fill when on), as in the dialogs.
/// Returns the response; `clicked()` means "toggle".
pub fn checkbox(ui: &mut Ui, on: bool, label: &str) -> Response {
    let font = theme::ui_font(13.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.into(), font, theme::TEXT_EMPHASIS);
    let size = vec2(14.0 + 8.0 + galley.size().x, galley.size().y.max(20.0));
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let bx = egui::Rect::from_min_size(
            egui::pos2(rect.left(), rect.center().y - 7.0),
            vec2(14.0, 14.0),
        );
        if on {
            p.rect_filled(bx, 3.0, theme::ACCENT);
            let pts = vec![
                egui::pos2(bx.left() + 3.0, bx.center().y),
                egui::pos2(bx.left() + 6.0, bx.bottom() - 3.5),
                egui::pos2(bx.right() - 3.0, bx.top() + 3.5),
            ];
            p.add(egui::Shape::line(pts, Stroke::new(1.6, theme::BG_EDITOR)));
        } else {
            let stroke = if resp.hovered() {
                theme::TEXT_SECONDARY
            } else {
                theme::TEXT_DIM
            };
            p.rect_stroke(bx, 3.0, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
        p.galley(
            egui::pos2(bx.right() + 8.0, rect.center().y - galley.size().y / 2.0),
            galley,
            theme::TEXT_EMPHASIS,
        );
    }
    resp
}

/// Small monospace key chip ("Esc", "Shift Shift").
pub fn kbd(ui: &mut Ui, text: &str) -> Response {
    let galley = ui
        .painter()
        .layout_no_wrap(text.into(), theme::mono(11.0), theme::TEXT_DIM);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(12.0, 4.0), Sense::hover());
    ui.painter().rect_filled(rect, 3.0, theme::BG_EDITOR);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, theme::TEXT_DIM);
    resp
}

/// Rounded filter chip ("All", "Files"): accent fill when active.
pub fn filter_chip(ui: &mut Ui, text: &str, active: bool) -> Response {
    let (font, fg, bg) = if active {
        (theme::semibold(12.0), theme::BG_EDITOR, theme::ACCENT)
    } else {
        (theme::ui_font(12.0), theme::TEXT, theme::BG_BUTTON)
    };
    let galley = ui.painter().layout_no_wrap(text.into(), font, fg);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + vec2(18.0, 6.0), Sense::click());
    let bg = if resp.hovered() && !active {
        theme::BORDER_BUTTON
    } else {
        bg
    };
    ui.painter().rect_filled(rect, rect.height() / 2.0, bg);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp
}
