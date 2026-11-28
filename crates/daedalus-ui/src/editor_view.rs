//! Tabbed code editor: tab strip, line-number gutter, virtualised text area
//! and minimap. Reads [`AppState`], emits [`Command`]s.
//!
//! Only the visible lines are laid out each frame, so the cost of a frame does
//! not depend on file length.

use daedalus_core::lsp::{self, Diagnostic, Severity};
use daedalus_core::state::EditorTab;
use daedalus_core::syntax::Highlight;
use daedalus_core::{AppState, Command, CommandBus, EditorAction, LineCol, TextBuffer};
use egui::{
    Align2, Color32, Id, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2, text::LayoutJob,
    vec2,
};
use ropey::RopeSlice;

use crate::icons::{self, Icon};
use crate::theme::{self, EDITOR_FONT_SIZE as FONT_SIZE, EDITOR_LINE_HEIGHT as LH};

const PAD_TOP: f32 = 12.0;
const PAD_LEFT: f32 = 16.0;
const TAB_WIDTH: usize = 4;
const TAB_STRIP_H: f32 = 34.0;
const MINIMAP_W: f32 = 72.0;
const CURRENT_LINE: Color32 = Color32::from_rgb(0x26, 0x28, 0x2E);

pub fn show(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    tab_strip(ui, state, bus);
    let Some(active) = state.active_editor else {
        empty_editor(ui);
        return;
    };
    let tab = &state.editors[active];
    let modal_open = state.dialog.is_some()
        || state.search_open
        || state.open_dialog.is_some()
        || state.pending_close.is_some()
        || state.pending_quit;
    let opts = ViewOptions {
        minimap: state.config.editor.show_minimap,
        current_line: state.config.editor.highlight_current_line,
        take_focus: !modal_open,
    };
    let diags: &[Diagnostic] = tab
        .path
        .as_ref()
        .and_then(|p| state.problems.by_file.get(p))
        .map_or(&[], Vec::as_slice);
    code_area(ui, active, tab, diags, opts, bus);
}

fn tab_strip(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let (strip, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), TAB_STRIP_H), Sense::hover());
    let p = ui.painter_at(strip);
    p.rect_filled(strip, 0.0, theme::BG_BAR);
    p.hline(
        strip.x_range(),
        strip.bottom() - 0.5,
        Stroke::new(1.0, theme::BORDER),
    );

    let mut x = strip.left();
    for (i, tab) in state.editors.iter().enumerate() {
        let active = state.active_editor == Some(i);
        let font = theme::ui_font(13.0);
        let color = if active {
            theme::TEXT_EMPHASIS
        } else {
            theme::TEXT_SECONDARY
        };
        let title = if tab.buffer.is_dirty() {
            format!("{} •", tab.title)
        } else {
            tab.title.clone()
        };
        let galley = p.layout_no_wrap(title, font, color);
        let close_w = 16.0;
        let w = 14.0 + galley.size().x + 8.0 + close_w + 10.0;
        let rect = Rect::from_min_size(pos2(x, strip.top()), vec2(w, TAB_STRIP_H - 1.0));
        let id = ui.scope_id().with(("editor_tab", i));
        let resp = ui.interact(rect, id, Sense::click());
        let close_rect = Rect::from_center_size(
            pos2(rect.right() - 10.0 - close_w / 2.0, rect.center().y),
            vec2(close_w, close_w),
        );
        let close = ui.interact(close_rect, id.with("close"), Sense::click());

        if active {
            p.rect_filled(rect, 0.0, theme::BG_EDITOR);
            p.rect_filled(
                Rect::from_min_size(rect.min, vec2(rect.width(), 2.0)),
                0.0,
                theme::ACCENT,
            );
        } else if resp.hovered() {
            p.rect_filled(rect, 0.0, theme::HOVER);
        }
        p.galley(
            pos2(rect.left() + 14.0, rect.center().y - galley.size().y / 2.0),
            galley,
            color,
        );
        if active || resp.hovered() || close.hovered() {
            if close.hovered() {
                p.rect_filled(close_rect, 3.0, theme::BG_BUTTON);
            }
            icons::paint(&p, close_rect.shrink(2.0), Icon::Close, theme::TEXT_DIM);
        }
        if close.clicked() || resp.middle_clicked() {
            bus.push(Command::CloseTab(i));
        } else if resp.clicked() {
            bus.push(Command::ActivateTab(i));
        }
        resp.on_hover_text(
            tab.path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| tab.title.clone()),
        );
        x += w;
    }
}

fn empty_editor(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().text(
        rect.center() - vec2(0.0, 12.0),
        Align2::CENTER_CENTER,
        "No files are open",
        theme::ui_font(14.0),
        theme::TEXT_SECONDARY,
    );
    ui.painter().text(
        rect.center() + vec2(0.0, 12.0),
        Align2::CENTER_CENTER,
        "Search Everywhere: Shift Shift   ·   Project view: Alt+1",
        theme::ui_font(12.0),
        theme::TEXT_DIM,
    );
    ui.allocate_rect(rect, Sense::hover());
}

#[derive(Clone, Copy)]
struct ViewOptions {
    minimap: bool,
    current_line: bool,
    take_focus: bool,
}

/// Per-buffer cached facts (recomputed only when the buffer version changes).
#[derive(Clone, Copy, Default)]
struct Cache {
    version: u64,
    max_visual_cols: usize,
    last_cursor: usize,
}

fn code_area(
    ui: &mut Ui,
    tab_index: usize,
    tab: &EditorTab,
    diags: &[Diagnostic],
    opts: ViewOptions,
    bus: &mut CommandBus,
) {
    let ViewOptions {
        minimap,
        current_line,
        take_focus,
    } = opts;
    let buf = &tab.buffer;
    let area = ui.available_rect_before_wrap();
    ui.allocate_rect(area, Sense::hover());
    let font = theme::mono(FONT_SIZE);
    let cw = ui.fonts_mut(|f| f.glyph_width(&font, 'M'));
    let lines = buf.len_lines();

    let digits = lines.max(1).to_string().len() as f32;
    let gutter_w = (digits * cw + 24.0).max(52.0);
    let minimap_w = if minimap { MINIMAP_W } else { 0.0 };
    let gutter = Rect::from_min_max(area.min, pos2(area.left() + gutter_w, area.bottom()));
    let minimap_rect = Rect::from_min_max(pos2(area.right() - minimap_w, area.top()), area.max);
    let text_rect = Rect::from_min_max(
        pos2(gutter.right() + 1.0, area.top()),
        pos2(minimap_rect.left(), area.bottom()),
    );

    let cache_id = Id::unique(("editor_cache", tab_index));
    let mut cache: Cache = ui.data(|d| d.get_temp(cache_id)).unwrap_or_default();
    if cache.version != buf.version() || cache.max_visual_cols == 0 {
        cache.max_visual_cols = (0..lines)
            .map(|l| visual_col(buf.line_content(l), usize::MAX))
            .max()
            .unwrap_or(0)
            .max(1);
        cache.version = buf.version();
    }
    let cursor = buf.cursor_line_col();
    let cursor_moved = cache.last_cursor != buf.cursor();
    cache.last_cursor = buf.cursor();
    ui.data_mut(|d| d.insert_temp(cache_id, cache));

    let scroll_id = Id::unique(("editor_scroll", tab_index));
    let jump_id = scroll_id.with("jump");
    let mut sa = ScrollArea::both()
        .id_salt(scroll_id)
        .auto_shrink(false)
        .scroll_source(
            egui::scroll_area::ScrollSource::MOUSE_WHEEL
                | egui::scroll_area::ScrollSource::SCROLL_BAR,
        );
    if let Some(y) = ui.data_mut(|d| d.remove_temp::<f32>(jump_id)) {
        sa = sa.vertical_scroll_offset(y);
    }

    let mut text_ui = ui.new_child(UiBuilder::new().max_rect(text_rect));
    text_ui.set_clip_rect(text_rect);
    let out = sa.show_viewport(&mut text_ui, |ui, viewport| {
        let content = vec2(
            PAD_LEFT + cache.max_visual_cols as f32 * cw + 64.0,
            PAD_TOP + lines as f32 * LH + text_rect.height() * 0.5,
        );
        let origin = ui.min_rect().min;
        let content_rect = Rect::from_min_size(origin, content);
        ui.allocate_rect(content_rect, Sense::hover());
        let text_id = Id::unique(("editor_text", tab_index));
        // Interact over the visible part only (the content can be huge).
        let resp = ui.interact(
            viewport.translate(origin.to_vec2()),
            text_id,
            Sense::click_and_drag(),
        );
        if take_focus && ui.memory(|m| m.focused().is_none()) {
            resp.request_focus();
        }
        if resp.has_focus() {
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    text_id,
                    egui::EventFilter {
                        tab: true,
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        escape: false,
                    },
                )
            });
            keyboard(ui, bus);
        }
        let painter = ui.painter();

        let first = (((viewport.top() - PAD_TOP) / LH).floor().max(0.0)) as usize;
        let last = ((((viewport.bottom() - PAD_TOP) / LH).ceil()) as usize + 1).min(lines);
        let line_top = |l: usize| origin.y + PAD_TOP + l as f32 * LH;
        let full_w = content.x.max(viewport.width() + viewport.left());

        // Current line.
        if current_line && (first..last).contains(&cursor.line) {
            painter.rect_filled(
                Rect::from_min_size(pos2(origin.x, line_top(cursor.line)), vec2(full_w, LH)),
                0.0,
                CURRENT_LINE,
            );
        }

        // Selection.
        if let Some(sel) = buf.selection() {
            let s = buf.line_col(sel.start);
            let e = buf.line_col(sel.end);
            for l in first.max(s.line)..last.min(e.line + 1) {
                let content = buf.line_content(l);
                let c0 = if l == s.line { s.col } else { 0 };
                let c1 = if l == e.line {
                    e.col
                } else {
                    content.len_chars()
                };
                let x0 = visual_col(content, c0) as f32 * cw;
                let mut x1 = visual_col(content, c1) as f32 * cw;
                if l != e.line {
                    x1 += cw * 0.6; // show the selected line break
                }
                painter.rect_filled(
                    Rect::from_min_max(
                        pos2(origin.x + PAD_LEFT + x0, line_top(l)),
                        pos2(origin.x + PAD_LEFT + x1, line_top(l) + LH),
                    ),
                    0.0,
                    theme::SELECTION,
                );
            }
        }

        // Text.
        let baseline_off = (LH - FONT_SIZE * 1.25) / 2.0;
        let highlights = tab
            .syntax
            .as_ref()
            .map(|s| s.highlight_lines(buf, first..last));
        for l in first..last {
            let hl = highlights.as_ref().map(|h| h[l - first].as_slice());
            let job = line_job(buf.line_content(l), hl, &font);
            let galley = painter.layout_job(job);
            painter.galley(
                pos2(origin.x + PAD_LEFT, line_top(l) + baseline_off),
                galley,
                theme::syntax::PLAIN,
            );
        }

        // Diagnostics: wavy underline, tooltip on hover.
        let hover = ui.ctx().pointer_hover_pos();
        let mut hovered: Vec<&Diagnostic> = Vec::new();
        for d in diags {
            if d.line < first || d.line >= last {
                continue;
            }
            let content = buf.line_content(d.line);
            let text = content.to_string();
            let c0 = lsp::char_col(&text, d.col, d.unit);
            let c1 = if d.end_line == d.line {
                lsp::char_col(&text, d.end_col, d.unit).max(c0 + 1)
            } else {
                content.len_chars().max(c0 + 1)
            };
            let x0 = origin.x + PAD_LEFT + visual_col(content, c0) as f32 * cw;
            let x1 = origin.x + PAD_LEFT + visual_col(content, c1) as f32 * cw;
            let x1 = x1.max(x0 + cw);
            let y = line_top(d.line) + LH - 3.0;
            squiggle(
                painter,
                x0,
                x1,
                y,
                crate::windows::problems::severity_color(d.severity),
            );
            let band =
                Rect::from_min_max(pos2(x0, line_top(d.line)), pos2(x1, line_top(d.line) + LH));
            if hover.is_some_and(|p| band.contains(p)) {
                hovered.push(d);
            }
        }
        if !hovered.is_empty() {
            egui::Tooltip::always_open(
                ui.ctx().clone(),
                ui.layer_id(),
                text_id.with("diagnostic"),
                egui::PopupAnchor::Pointer,
            )
            .show(|ui| {
                for d in &hovered {
                    let mut t = d.message.clone();
                    if let Some(code) = &d.code {
                        t.push_str(&format!("  [{code}]"));
                    }
                    ui.label(
                        egui::RichText::new(t)
                            .color(crate::windows::problems::severity_color(d.severity)),
                    );
                }
            });
        }

        // Caret.
        let caret_x =
            origin.x + PAD_LEFT + visual_col(buf.line_content(cursor.line), cursor.col) as f32 * cw;
        let caret = Rect::from_min_size(pos2(caret_x - 1.0, line_top(cursor.line)), vec2(2.0, LH));
        let blink_on = ui.input(|i| (i.time * 1.6).fract() < 0.6);
        if resp.has_focus() && blink_on || !resp.has_focus() && take_focus {
            painter.rect_filled(caret, 0.0, theme::TEXT_EMPHASIS);
        }
        if resp.has_focus() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(300));
        }
        if cursor_moved {
            ui.scroll_to_rect(caret.expand2(vec2(cw * 4.0, LH)), None);
        }

        // Mouse → caret.
        if let Some(pos) = resp.interact_pointer_pos()
            && resp.double_clicked()
        {
            let idx = pos_to_char(buf, pos - origin, cw);
            bus.push(Command::Edit(EditorAction::SelectWord { char_idx: idx }));
        } else if let Some(pos) = resp.interact_pointer_pos()
            && (resp.clicked() || resp.drag_started() || resp.dragged())
        {
            let extend = resp.dragged() && !resp.drag_started() || ui.input(|i| i.modifiers.shift);
            let idx = pos_to_char(buf, pos - origin, cw);
            bus.push(Command::Edit(EditorAction::SetCursor {
                char_idx: idx,
                extend,
            }));
            resp.request_focus();
        }
        resp.on_hover_cursor(egui::CursorIcon::Text);
    });
    let offset_y = out.state.clamped_offset().y;

    // Gutter (outside the scroll area so it never scrolls horizontally).
    let gp = ui.painter_at(gutter);
    gp.rect_filled(gutter, 0.0, theme::BG_EDITOR);
    gp.vline(
        gutter.right() + 0.5,
        gutter.y_range(),
        Stroke::new(1.0, theme::BG_BAR),
    );
    let first = ((offset_y - PAD_TOP) / LH).floor().max(0.0) as usize;
    let visible = (area.height() / LH).ceil() as usize + 2;
    for l in first..(first + visible).min(lines) {
        let y = gutter.top() + PAD_TOP + l as f32 * LH - offset_y + LH / 2.0;
        let worst = diags
            .iter()
            .filter(|d| d.line == l)
            .map(|d| d.severity)
            .min();
        let color = match worst {
            Some(Severity::Error) => theme::ERROR,
            Some(Severity::Warning) => theme::WARNING,
            _ if l == cursor.line => theme::TEXT_SECONDARY,
            _ => theme::GUTTER_TEXT,
        };
        gp.text(
            pos2(gutter.right() - 12.0, y),
            Align2::RIGHT_CENTER,
            (l + 1).to_string(),
            font.clone(),
            color,
        );
    }

    if minimap {
        let viewport_h = text_rect.height();
        if let Some(y) = minimap_ui(ui, minimap_rect, buf, diags, offset_y, viewport_h) {
            ui.data_mut(|d| d.insert_temp(jump_id, y));
            ui.ctx().request_repaint();
        }
    }
}

/// Colour for a highlight class.
pub fn highlight_color(h: Highlight) -> egui::Color32 {
    use theme::syntax as c;
    match h {
        Highlight::Plain => c::PLAIN,
        Highlight::Keyword => c::KEYWORD,
        Highlight::String => c::STRING,
        Highlight::Comment => c::COMMENT,
        Highlight::Function => c::FUNCTION,
        Highlight::Number => c::NUMBER,
        Highlight::Type | Highlight::Constant => c::TYPE,
        Highlight::Annotation => c::ANNOTATION,
    }
}

/// Layout job for one line, with tabs expanded and coloured runs.
/// `hl` holds one class per byte of the line.
fn line_job(line: RopeSlice<'_>, hl: Option<&[Highlight]>, font: &egui::FontId) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut run = String::new();
    let mut run_kind = Highlight::Plain;
    let mut col = 0;
    let mut byte = 0;
    let flush = |run: &mut String, kind: Highlight, job: &mut LayoutJob| {
        if !run.is_empty() {
            job.append(
                run,
                0.0,
                egui::TextFormat::simple(font.clone(), highlight_color(kind)),
            );
            run.clear();
        }
    };
    for c in line.chars() {
        let kind = hl.and_then(|h| h.get(byte).copied()).unwrap_or_default();
        if kind != run_kind {
            flush(&mut run, run_kind, &mut job);
            run_kind = kind;
        }
        if c == '\t' {
            let n = TAB_WIDTH - col % TAB_WIDTH;
            run.extend(std::iter::repeat_n(' ', n));
            col += n;
        } else {
            run.push(c);
            col += 1;
        }
        byte += c.len_utf8();
    }
    flush(&mut run, run_kind, &mut job);
    job
}

/// Translate key events into editor commands (runs while the editor has focus).
fn keyboard(ui: &Ui, bus: &mut CommandBus) {
    use egui::{Event, Key};
    let events = ui.input(|i| i.events.clone());
    for ev in events {
        let action = match ev {
            Event::Text(t) => Some(EditorAction::Insert(t)),
            Event::Copy => {
                bus.push(Command::Copy);
                None
            }
            Event::Cut => {
                bus.push(Command::Cut);
                None
            }
            Event::Paste(t) => {
                bus.push(Command::Paste(t));
                None
            }
            Event::Key {
                key,
                pressed: true,
                modifiers: m,
                ..
            } => {
                let extend = m.shift;
                let word = m.command || m.alt;
                match key {
                    Key::ArrowLeft => Some(EditorAction::Left { extend, word }),
                    Key::ArrowRight => Some(EditorAction::Right { extend, word }),
                    Key::ArrowUp => Some(EditorAction::Up { extend }),
                    Key::ArrowDown => Some(EditorAction::Down { extend }),
                    Key::PageUp => Some(EditorAction::PageUp { extend }),
                    Key::PageDown => Some(EditorAction::PageDown { extend }),
                    Key::Home => Some(EditorAction::Home { extend }),
                    Key::End => Some(EditorAction::End { extend }),
                    Key::Enter if !m.command && !m.alt => Some(EditorAction::Newline),
                    Key::Backspace => Some(EditorAction::Backspace),
                    Key::Delete => Some(EditorAction::Delete),
                    Key::Tab if !m.shift => Some(EditorAction::Indent),
                    _ => None,
                }
            }
            _ => None,
        };
        if let Some(a) = action {
            bus.push(Command::Edit(a));
        }
    }
}

/// Visual column (tabs expanded) of char column `col` in `line`.
fn visual_col(line: RopeSlice<'_>, col: usize) -> usize {
    let mut v = 0;
    for c in line.chars().take(col) {
        v += if c == '\t' {
            TAB_WIDTH - v % TAB_WIDTH
        } else {
            1
        };
    }
    v
}

/// Char index for a point relative to the content origin.
fn pos_to_char(buf: &TextBuffer, rel: egui::Vec2, cw: f32) -> usize {
    let line = (((rel.y - PAD_TOP) / LH).floor().max(0.0) as usize).min(buf.len_lines() - 1);
    let target = ((rel.x - PAD_LEFT) / cw).round().max(0.0) as usize;
    let content = buf.line_content(line);
    let mut v = 0;
    let mut col = 0;
    for c in content.chars() {
        let w = if c == '\t' {
            TAB_WIDTH - v % TAB_WIDTH
        } else {
            1
        };
        // Snap to whichever side of the glyph is nearer.
        if target < v + w.div_ceil(2) {
            break;
        }
        v += w;
        col += 1;
    }
    buf.char_idx(LineCol { line, col })
}

/// Paints the minimap; returns a new scroll offset when clicked/dragged.
/// Wavy underline from `x0` to `x1` at baseline `y`.
fn squiggle(p: &egui::Painter, x0: f32, x1: f32, y: f32, color: egui::Color32) {
    let mut pts = Vec::new();
    let mut x = x0;
    let mut up = false;
    while x <= x1 {
        pts.push(pos2(x, if up { y - 1.5 } else { y + 1.0 }));
        up = !up;
        x += 2.5;
    }
    if pts.len() >= 2 {
        p.add(egui::Shape::line(pts, Stroke::new(1.0, color)));
    }
}

fn minimap_ui(
    ui: &mut Ui,
    rect: Rect,
    buf: &TextBuffer,
    diags: &[Diagnostic],
    offset_y: f32,
    viewport_h: f32,
) -> Option<f32> {
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 0.0, theme::BG_EDITOR);
    p.vline(
        rect.left() + 0.5,
        rect.y_range(),
        Stroke::new(1.0, theme::BG_BAR),
    );
    let inner = rect.shrink2(vec2(14.0, 8.0));
    let lines = buf.len_lines().max(1);
    // Minimap pixels per line: 3 px for short files, compressed for long ones.
    let rh = (inner.height() / lines as f32).min(3.0);
    let step_px = rh.max(1.5);
    let max_cols = 80.0;
    let mut y = inner.top();
    while y < inner.bottom() {
        let l = ((y - inner.top()) / rh) as usize;
        if l >= lines {
            break;
        }
        let content = buf.line_content(l);
        let indent = content.chars().take_while(|c| c.is_whitespace()).count() as f32;
        let len = content.len_chars() as f32;
        if len > indent {
            let x0 = inner.left() + (indent / max_cols).min(1.0) * inner.width();
            let x1 = inner.left() + (len / max_cols).min(1.0) * inner.width();
            p.rect_filled(
                Rect::from_min_max(
                    pos2(x0, y),
                    pos2(x1.max(x0 + 1.0), y + (step_px - 1.0).max(1.0)),
                ),
                0.0,
                theme::BG_BAR,
            );
        }
        y += step_px;
    }

    // Viewport indicator: minimap px per document px.
    let scale = rh / LH;
    // Problem markers on the right edge.
    for d in diags {
        let y = inner.top() + d.line as f32 * rh;
        if y <= inner.bottom() {
            p.rect_filled(
                Rect::from_min_size(pos2(rect.right() - 5.0, y), vec2(4.0, 3.0)),
                0.0,
                crate::windows::problems::severity_color(d.severity),
            );
        }
    }
    let doc_h = PAD_TOP + lines as f32 * LH;
    let top = inner.top() + offset_y * scale;
    let h = (viewport_h * scale).max(12.0);
    let indicator = Rect::from_min_size(pos2(rect.right() - 16.0, top), vec2(10.0, h));
    p.rect_filled(indicator, 2.0, theme::ACCENT.gamma_multiply(0.35));

    let resp = ui.interact(rect, ui.scope_id().with("minimap"), Sense::click_and_drag());
    if let Some(pos) = resp.interact_pointer_pos()
        && (resp.clicked() || resp.dragged())
    {
        let target = (pos.y - inner.top()) / scale - viewport_h / 2.0;
        return Some(target.clamp(0.0, (doc_h - viewport_h * 0.5).max(0.0)));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visual_columns_expand_tabs() {
        let b = TextBuffer::from_text("\tab\tc");
        let l = b.line_content(0);
        assert_eq!(visual_col(l, 0), 0);
        assert_eq!(visual_col(l, 1), 4);
        assert_eq!(visual_col(l, 3), 6);
        assert_eq!(visual_col(l, 4), 8);
    }

    #[test]
    fn clicks_map_to_chars() {
        let b = TextBuffer::from_text("hello\n\tworld");
        let cw = 8.0;
        let at = |line: f32, x_cols: f32| {
            pos_to_char(
                &b,
                vec2(PAD_LEFT + x_cols * cw, PAD_TOP + line * LH + 2.0),
                cw,
            )
        };
        assert_eq!(at(0.0, 0.0), 0);
        assert_eq!(at(0.0, 2.0), 2);
        assert_eq!(at(0.0, 99.0), 5);
        // Inside the tab (visual cols 0..4) snaps to either side.
        assert_eq!(at(1.0, 1.0), 6);
        assert_eq!(at(1.0, 3.0), 7);
        assert_eq!(at(1.0, 5.0), 8);
        assert_eq!(at(9.0, 0.0), 6);
    }
}
