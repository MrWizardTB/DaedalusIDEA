//! Daedalus Academy: the tutorial library (Academy edition only).
//!
//! - [`library`]: the whole window when no editor is shown (it takes the
//!   Welcome screen's place): the shelves of tutorials, then a tutorial with
//!   its chapter sidebar and the chapter page.
//! - [`show`]: the Academy tool window beside the editor: the open chapter,
//!   so an example can be read while it runs.
//!
//! A chapter page is Markdown with runnable examples (**Try it**), their
//! output, and quizzes.

use daedalus_core::academy::library::{Example, Piece, Question, Tutorial};
use daedalus_core::academy::markdown::{Block, Span};
use daedalus_core::academy_state::{AcademyAction, Reading};
use daedalus_core::syntax::Highlight;
use daedalus_core::{AppState, Command, CommandBus, WindowId};
use egui::text::LayoutJob;
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Rect, RichText,
    ScrollArea, Sense, Stroke, Ui, pos2, vec2,
};

use crate::editor_view::highlight_color;
use crate::icons::{self, Icon};
use crate::theme;
use crate::widgets::{self, ButtonKind};

const HEADER_H: f32 = 56.0;
const SIDEBAR_W: f32 = 280.0;
const PAGE_W: f32 = 860.0;
const CARD_W: f32 = 300.0;
const CARD_H: f32 = 170.0;

fn act(bus: &mut CommandBus, a: AcademyAction) {
    bus.push(Command::Academy(a));
}

fn wrapped(ui: &mut Ui, text: impl Into<String>, font: FontId, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text.into()).font(font).color(color)).wrap());
}

/// Short mark and colour of a tutorial's badge.
fn badge(t: &Tutorial) -> (&'static str, Color32) {
    match t.id.as_str() {
        "python" => ("Py", Color32::from_rgb(0x3b, 0x77, 0xa8)),
        "rust" => ("Rs", Color32::from_rgb(0xb7, 0x41, 0x0e)),
        "c" => ("C", Color32::from_rgb(0x55, 0x5f, 0x9e)),
        "java" => ("Jv", Color32::from_rgb(0xc2, 0x6b, 0x1c)),
        "go" => ("Go", Color32::from_rgb(0x00, 0x8e, 0xa8)),
        "html" => ("<>", Color32::from_rgb(0xd0, 0x4a, 0x2a)),
        "css" => ("{}", Color32::from_rgb(0x2f, 0x6f, 0xd0)),
        "javascript" => ("JS", Color32::from_rgb(0xb8, 0x9a, 0x10)),
        "sql" => ("DB", Color32::from_rgb(0x3d, 0x8b, 0x5a)),
        "cpp" => ("C++", Color32::from_rgb(0x00, 0x59, 0x9c)),
        "csharp" => ("C#", Color32::from_rgb(0x68, 0x21, 0x7a)),
        "kotlin" => ("Kt", Color32::from_rgb(0x7f, 0x52, 0xff)),
        "php" => ("PHP", Color32::from_rgb(0x4f, 0x5b, 0x93)),
        "typescript" => ("TS", Color32::from_rgb(0x31, 0x78, 0xc6)),
        "dsa" => ("DS", Color32::from_rgb(0x2e, 0x7d, 0x6b)),
        "regex" => (".*", Color32::from_rgb(0xa1, 0x4a, 0x8c)),
        "bash" => ("$_", Color32::from_rgb(0x2b, 0x2f, 0x36)),
        "git" => ("Git", Color32::from_rgb(0xe0, 0x4e, 0x39)),
        _ => ("•", theme::accent()),
    }
}

fn paint_badge(ui: &Ui, rect: Rect, t: &Tutorial) {
    let (mark, color) = badge(t);
    ui.painter().rect_filled(rect, 8.0, color);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        mark,
        theme::semibold(rect.height() * 0.42),
        Color32::WHITE,
    );
}

/// Name a painted control for screen readers (and UI tests).
fn labelled(resp: &egui::Response, text: &str) {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, text));
}

fn progress_bar(ui: &Ui, rect: Rect, done: usize, total: usize) {
    ui.painter()
        .rect_filled(rect, rect.height() / 2.0, theme::bg_button());
    if total > 0 && done > 0 {
        let w = rect.width() * (done as f32 / total as f32).min(1.0);
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(w, rect.height())),
            rect.height() / 2.0,
            theme::accent(),
        );
    }
}

// ---- The library (full window) -----------------------------------------------

/// The library, taking the whole window.
pub fn library(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    egui::CentralPanel::no_frame().show(ui, |ui| {
        let full = ui.max_rect();
        ui.painter().rect_filled(full, 0.0, theme::bg_editor());
        let header = Rect::from_min_size(full.min, vec2(full.width(), HEADER_H));
        let mut hui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(header.shrink2(vec2(20.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        ui.painter().rect_filled(header, 0.0, theme::bg_bar());
        ui.painter().hline(
            header.x_range(),
            header.bottom() - 0.5,
            Stroke::new(1.0, theme::border()),
        );
        header_bar(&mut hui, state, bus);
        let body = Rect::from_min_max(pos2(full.left(), header.bottom()), full.max);
        let mut bui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(body)
                .layout(Layout::top_down(Align::Min)),
        );
        let a = &state.academy;
        if let Some(e) = &a.error {
            bui.add_space(40.0);
            wrapped(
                &mut bui,
                format!("The library did not load: {e}"),
                theme::ui_font(14.0),
                theme::error(),
            );
        } else if let Some(r) = &a.reading {
            tutorial_view(&mut bui, body, state, r, bus);
        } else {
            home(&mut bui, state, bus);
        }
    });
}

fn header_bar(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    ui.spacing_mut().item_spacing.x = 10.0;
    let (logo, resp) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    icons::paint(ui.painter(), logo, Icon::Logo, theme::accent());
    let title = widgets::text(
        ui,
        "Daedalus Academy",
        theme::semibold(16.0),
        theme::text_emphasis(),
    )
    .interact(Sense::click());
    if resp.clicked() || title.clicked() {
        act(bus, AcademyAction::Home);
    }
    ui.add_space(18.0);
    let a = &state.academy;
    let home = a.reading.is_none();
    if widgets::filter_chip(ui, "All tutorials", home && a.category.is_none()).clicked() {
        act(bus, AcademyAction::Category(None));
        act(bus, AcademyAction::Home);
    }
    // Only shelves that hold a tutorial get a chip (no empty "Databases").
    for c in daedalus_core::academy::library::CATEGORIES
        .iter()
        .filter(|c| a.tutorials.iter().any(|t| t.category == **c))
    {
        let on = home && a.category.as_deref() == Some(*c);
        if widgets::filter_chip(ui, c, on).clicked() {
            act(bus, AcademyAction::Category(Some((*c).to_owned())));
            act(bus, AcademyAction::Home);
        }
    }
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if state.project.root.is_some()
            && widgets::button(ui, ButtonKind::Secondary, "Back to Editor").clicked()
        {
            bus.push(Command::CloseWindow(WindowId::Welcome));
        }
        // The education edition has no projects of your own.
        if Command::OpenProjectDialog.in_edition()
            && widgets::button(ui, ButtonKind::Secondary, "Open Project").clicked()
        {
            bus.push(Command::OpenProjectDialog);
        }
        if Command::NewProject.in_edition()
            && widgets::button(ui, ButtonKind::Secondary, "New Project").clicked()
        {
            bus.push(Command::NewProject);
        }
        let w = 260.0f32.min(ui.available_width() - 8.0).max(120.0);
        let (changed, _) = widgets::text_input_sized(
            ui,
            "academy_search",
            &a.search,
            vec2(w, 30.0),
            "Search tutorials and chapters",
            false,
            false,
        );
        if let Some(q) = changed {
            act(bus, AcademyAction::Search(q));
            act(bus, AcademyAction::Home);
        }
    });
}

fn home(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let a = &state.academy;
    ScrollArea::vertical()
        .id_salt("academy_home")
        .auto_shrink(false)
        .show(ui, |ui| {
            let avail = ui.available_width();
            let pad = ((avail - 1280.0) / 2.0).max(40.0);
            Frame::new()
                .inner_margin(Margin {
                    left: pad as i8,
                    right: pad as i8,
                    top: 32,
                    bottom: 40,
                })
                .show(ui, |ui| {
                    ui.set_width(avail - 2.0 * pad);
                    home_body(ui, state, a, bus);
                });
        });
}

fn home_body(
    ui: &mut Ui,
    _state: &AppState,
    a: &daedalus_core::academy_state::AcademyUi,
    bus: &mut CommandBus,
) {
    let chapters: usize = a.tutorials.iter().map(|t| t.chapters.len()).sum();
    widgets::text(
        ui,
        "Learn to program, one chapter at a time",
        theme::semibold(26.0),
        theme::text_emphasis(),
    );
    ui.add_space(4.0);
    wrapped(
        ui,
        format!(
            "{} tutorials · {chapters} chapters · examples you can run with one click · quick quizzes. Everything works offline.",
            a.tutorials.len()
        ),
        theme::ui_font(14.0),
        theme::text_secondary(),
    );
    ui.add_space(20.0);

    if a.search.trim().is_empty()
        && let Some((tid, cid)) = &a.resume
        && let Some((_, t)) = a.tutorial(tid)
        && let Some(c) = t.chapter_index(cid).map(|i| &t.chapters[i])
    {
        continue_card(ui, a, t, &c.title, bus);
        ui.add_space(24.0);
    }

    let shelf = a.shelf();
    if shelf.is_empty() {
        ui.add_space(20.0);
        wrapped(
            ui,
            format!("Nothing matches “{}”.", a.search.trim()),
            theme::ui_font(14.0),
            theme::text_dim(),
        );
        return;
    }
    let searching = !a.search.trim().is_empty();
    for cat in daedalus_core::academy::library::CATEGORIES {
        let items: Vec<&(usize, Vec<usize>)> = shelf
            .iter()
            .filter(|(i, _)| a.tutorials[*i].category == *cat)
            .collect();
        if items.is_empty() {
            continue;
        }
        widgets::text(ui, *cat, theme::semibold(18.0), theme::text_emphasis());
        ui.add_space(10.0);
        let cols = ((ui.available_width() + 16.0) / (CARD_W + 16.0))
            .floor()
            .max(1.0) as usize;
        let card_w = (ui.available_width() - 16.0 * (cols as f32 - 1.0)) / cols as f32;
        for row in items.chunks(cols) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                for (i, _) in row {
                    tutorial_card(ui, a, &a.tutorials[*i], card_w, bus);
                }
            });
            if searching {
                for (i, hits) in row {
                    let t = &a.tutorials[*i];
                    for ci in hits.iter().take(8) {
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            if widgets::link(
                                ui,
                                &format!("{} › {}", t.title, t.chapters[*ci].title),
                            )
                            .clicked()
                            {
                                act(
                                    bus,
                                    AcademyAction::Open {
                                        tutorial: t.id.clone(),
                                        chapter: Some(t.chapters[*ci].id.clone()),
                                    },
                                );
                            }
                        });
                    }
                }
            }
            ui.add_space(16.0);
        }
        ui.add_space(12.0);
    }
}

fn continue_card(
    ui: &mut Ui,
    a: &daedalus_core::academy_state::AcademyUi,
    t: &Tutorial,
    chapter: &str,
    bus: &mut CommandBus,
) {
    let w = ui.available_width().min(760.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 84.0), Sense::click());
    labelled(&resp, &format!("Continue: {} › {chapter}", t.title));
    let p = ui.painter();
    p.rect(
        rect,
        10.0,
        if resp.hovered() {
            theme::hover()
        } else {
            theme::bg_card()
        },
        Stroke::new(1.0, theme::accent_tint(140)),
        egui::StrokeKind::Inside,
    );
    paint_badge(
        ui,
        Rect::from_min_size(rect.min + vec2(18.0, 18.0), vec2(48.0, 48.0)),
        t,
    );
    let x = rect.left() + 84.0;
    p.text(
        pos2(x, rect.top() + 20.0),
        Align2::LEFT_TOP,
        "CONTINUE WHERE YOU LEFT OFF",
        theme::semibold(11.0),
        theme::accent(),
    );
    p.text(
        pos2(x, rect.top() + 38.0),
        Align2::LEFT_TOP,
        format!("{} › {chapter}", t.title),
        theme::semibold(16.0),
        theme::text_emphasis(),
    );
    let done = a.read_count(t);
    p.text(
        pos2(rect.right() - 20.0, rect.top() + 24.0),
        Align2::RIGHT_TOP,
        format!("{done} of {} read", t.chapters.len()),
        theme::ui_font(12.0),
        theme::text_secondary(),
    );
    progress_bar(
        ui,
        Rect::from_min_size(
            pos2(rect.right() - 180.0, rect.top() + 46.0),
            vec2(160.0, 6.0),
        ),
        done,
        t.chapters.len(),
    );
    if resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        act(bus, AcademyAction::Continue);
    }
}

fn tutorial_card(
    ui: &mut Ui,
    a: &daedalus_core::academy_state::AcademyUi,
    t: &Tutorial,
    w: f32,
    bus: &mut CommandBus,
) {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, CARD_H), Sense::click());
    labelled(&resp, &t.title);
    let hovered = resp.hovered();
    let p = ui.painter();
    p.rect(
        rect,
        10.0,
        if hovered {
            theme::hover()
        } else {
            theme::bg_card()
        },
        Stroke::new(
            1.0,
            if hovered {
                theme::accent_tint(160)
            } else {
                theme::border()
            },
        ),
        egui::StrokeKind::Inside,
    );
    let inner = rect.shrink(16.0);
    paint_badge(ui, Rect::from_min_size(inner.min, vec2(40.0, 40.0)), t);
    p.text(
        pos2(inner.left() + 52.0, inner.top() + 2.0),
        Align2::LEFT_TOP,
        &t.title,
        theme::semibold(15.5),
        theme::text_emphasis(),
    );
    p.text(
        pos2(inner.left() + 52.0, inner.top() + 23.0),
        Align2::LEFT_TOP,
        format!("{} · {} chapters", t.level, t.chapters.len()),
        theme::ui_font(12.0),
        theme::text_dim(),
    );
    let summary = p.layout(
        t.summary.clone(),
        theme::ui_font(12.5),
        theme::text_secondary(),
        inner.width(),
    );
    let clip = Rect::from_min_size(
        pos2(inner.left(), inner.top() + 54.0),
        vec2(inner.width(), 52.0),
    );
    p.with_clip_rect(clip)
        .galley(clip.min, summary, theme::text_secondary());
    let done = a.read_count(t);
    let bottom = inner.bottom();
    if done > 0 {
        progress_bar(
            ui,
            Rect::from_min_size(
                pos2(inner.left(), bottom - 6.0),
                vec2(inner.width() - 90.0, 6.0),
            ),
            done,
            t.chapters.len(),
        );
        p.text(
            pos2(inner.right(), bottom - 3.0),
            Align2::RIGHT_CENTER,
            format!("{done}/{} read", t.chapters.len()),
            theme::ui_font(11.5),
            theme::text_secondary(),
        );
    } else {
        p.text(
            pos2(inner.left(), bottom - 3.0),
            Align2::LEFT_CENTER,
            "Start reading →",
            theme::semibold(12.5),
            theme::accent(),
        );
    }
    if resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
    {
        act(
            bus,
            AcademyAction::Open {
                tutorial: t.id.clone(),
                chapter: None,
            },
        );
    }
}

// ---- A tutorial: sidebar + chapter ---------------------------------------------

fn tutorial_view(ui: &mut Ui, body: Rect, state: &AppState, r: &Reading, bus: &mut CommandBus) {
    let a = &state.academy;
    let Some(t) = a.tutorials.get(r.tutorial) else {
        return;
    };
    let side = Rect::from_min_size(
        body.min,
        vec2(SIDEBAR_W.min(body.width() * 0.35), body.height()),
    );
    ui.painter().rect_filled(side, 0.0, theme::bg_bar());
    ui.painter().vline(
        side.right() + 0.5,
        side.y_range(),
        Stroke::new(1.0, theme::border()),
    );
    let mut sui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(side)
            .layout(Layout::top_down(Align::Min)),
    );
    sidebar(&mut sui, a, t, r, bus);

    let main = Rect::from_min_max(pos2(side.right() + 1.0, body.top()), body.max);
    let mut mui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(main)
            .layout(Layout::top_down(Align::Min)),
    );
    ScrollArea::vertical()
        .id_salt(("academy_page", r.tutorial, r.chapter))
        .auto_shrink(false)
        .show(&mut mui, |ui| {
            let avail = ui.available_width();
            let w = PAGE_W.min(avail - 64.0).max(200.0);
            let pad = ((avail - w) / 2.0).max(24.0);
            Frame::new()
                .inner_margin(Margin {
                    left: pad as i8,
                    right: pad as i8,
                    top: 24,
                    bottom: 48,
                })
                .show(ui, |ui| {
                    ui.set_width(w);
                    chapter_page(ui, t, r, true, bus);
                });
        });
}

fn sidebar(
    ui: &mut Ui,
    a: &daedalus_core::academy_state::AcademyUi,
    t: &Tutorial,
    r: &Reading,
    bus: &mut CommandBus,
) {
    let inner = ui.max_rect().shrink2(vec2(14.0, 16.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(inner), |ui| {
        ui.horizontal(|ui| {
            let (b, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            paint_badge(ui, b, t);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                widgets::text(ui, &t.title, theme::semibold(15.0), theme::text_emphasis());
                let done = a.read_count(t);
                widgets::text(
                    ui,
                    format!("{done} of {} chapters read", t.chapters.len()),
                    theme::ui_font(11.5),
                    theme::text_dim(),
                );
            });
        });
        ui.add_space(6.0);
        let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
        progress_bar(ui, bar, a.read_count(t), t.chapters.len());
        ui.add_space(10.0);
        ScrollArea::vertical()
            .id_salt(("academy_toc", &t.id))
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let mut section = "";
                for (i, c) in t.chapters.iter().enumerate() {
                    if c.section != section {
                        section = &c.section;
                        ui.add_space(10.0);
                        widgets::text(
                            ui,
                            section.to_uppercase(),
                            theme::semibold(10.5),
                            theme::text_dim(),
                        );
                        ui.add_space(4.0);
                    }
                    if toc_row(ui, &c.title, i == r.chapter, a.is_done(&t.id, &c.id)).clicked() {
                        act(bus, AcademyAction::Chapter(i));
                    }
                }
            });
    });
}

fn toc_row(ui: &mut Ui, title: &str, selected: bool, read: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
    labelled(&resp, title);
    let p = ui.painter();
    if selected {
        p.rect_filled(rect, 5.0, theme::accent_tint(40));
        p.rect_filled(
            Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
            1.5,
            theme::accent(),
        );
    } else if resp.hovered() {
        p.rect_filled(rect, 5.0, theme::hover());
    }
    let color = if selected {
        theme::text_emphasis()
    } else {
        theme::text()
    };
    let font = if selected {
        theme::semibold(13.0)
    } else {
        theme::ui_font(13.0)
    };
    let text = widgets::elide(ui, title, font.clone(), rect.width() - 40.0);
    p.text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        color,
    );
    if read {
        p.text(
            pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            "✓",
            theme::ui_font(12.0),
            theme::success(),
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Previous / Next, with the chapter titles.
fn page_nav(ui: &mut Ui, t: &Tutorial, r: &Reading, bus: &mut CommandBus) {
    ui.horizontal(|ui| {
        if r.chapter > 0 {
            let prev = &t.chapters[r.chapter - 1].title;
            if widgets::button(ui, ButtonKind::Secondary, &format!("‹  {prev}")).clicked() {
                act(bus, AcademyAction::Prev);
            }
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(next) = t.chapters.get(r.chapter + 1) {
                if widgets::button(ui, ButtonKind::Accent, &format!("{}  ›", next.title)).clicked()
                {
                    act(bus, AcademyAction::Next);
                }
            } else {
                widgets::text(
                    ui,
                    "You reached the end of this tutorial.",
                    theme::ui_font(13.0),
                    theme::success(),
                );
            }
        });
    });
}

/// The chapter page; `wide` adds the breadcrumb and the top navigation.
fn chapter_page(ui: &mut Ui, t: &Tutorial, r: &Reading, wide: bool, bus: &mut CommandBus) {
    let Some(c) = t.chapters.get(r.chapter) else {
        return;
    };
    if wide {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if widgets::link(ui, "Library").clicked() {
                act(bus, AcademyAction::Home);
            }
            widgets::text(ui, "›", theme::ui_font(12.5), theme::text_dim());
            widgets::text(ui, &t.title, theme::ui_font(12.5), theme::text_secondary());
            widgets::text(ui, "›", theme::ui_font(12.5), theme::text_dim());
            widgets::text(
                ui,
                &c.section,
                theme::ui_font(12.5),
                theme::text_secondary(),
            );
        });
        ui.add_space(12.0);
        page_nav(ui, t, r, bus);
        ui.add_space(14.0);
    }
    pieces(ui, &t.id, r, bus);
    ui.add_space(22.0);
    widgets::hairline(ui);
    ui.add_space(14.0);
    page_nav(ui, t, r, bus);
}

fn pieces(ui: &mut Ui, tutorial: &str, r: &Reading, bus: &mut CommandBus) {
    ui.spacing_mut().item_spacing.y = 8.0;
    for (i, piece) in r.pieces.iter().enumerate() {
        let hl = r.highlights.get(i).map(Vec::as_slice).unwrap_or_default();
        match piece {
            Piece::Text(Block::Code { lang, text }) => {
                let lang = lang.split_whitespace().next().unwrap_or("");
                code_box(ui, ("code", i), lang, text, hl, None, bus);
            }
            Piece::Text(Block::Image { alt, src }) => figure(ui, tutorial, src, alt),
            Piece::Text(b) => block(ui, b),
            Piece::Example(n, e) => example(ui, i, *n, e, hl, bus),
            Piece::Quiz(qs) => quiz(ui, qs, r, bus),
        }
    }
}

fn language_label(lang: &str) -> &str {
    match lang {
        "python" | "py" => "Python",
        "rust" | "rs" => "Rust",
        "javascript" | "js" => "JavaScript",
        "go" => "Go",
        "java" => "Java",
        "c" => "C",
        "sql" => "SQL",
        "cpp" | "c++" => "C++",
        "csharp" | "cs" => "C#",
        "kotlin" | "kt" => "Kotlin",
        "php" => "PHP",
        "typescript" | "ts" => "TypeScript",
        "html" => "HTML",
        "css" => "CSS",
        "bash" | "sh" | "shell" => "Terminal",
        "" | "text" => "",
        other => other,
    }
}

/// One code line per row, coloured as in the editor.
fn code_job(code: &str, hl: &[Vec<Highlight>], font: &FontId) -> LayoutJob {
    let mut job = LayoutJob::default();
    let plain = theme::syntax::plain();
    for (li, line) in code.split('\n').enumerate() {
        if li > 0 {
            job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), plain));
        }
        let classes = hl.get(li);
        let mut start = 0;
        let class_at = |b: usize| classes.and_then(|c| c.get(b)).copied().unwrap_or_default();
        let bytes: Vec<usize> = line
            .char_indices()
            .map(|(b, _)| b)
            .chain([line.len()])
            .collect();
        for w in 1..bytes.len() {
            let (b, prev) = (bytes[w], bytes[w - 1]);
            if b == line.len() || class_at(b) != class_at(prev) {
                job.append(
                    &line[start..b],
                    0.0,
                    egui::TextFormat::simple(font.clone(), highlight_color(class_at(start))),
                );
                start = b;
            }
        }
    }
    job
}

/// A code box with a language strip; `run`: the Try it example index.
fn code_box(
    ui: &mut Ui,
    id: (&str, usize),
    lang: &str,
    code: &str,
    hl: &[Vec<Highlight>],
    run: Option<usize>,
    bus: &mut CommandBus,
) {
    let label = language_label(lang);
    Frame::new()
        .fill(theme::bg_bar())
        .stroke(Stroke::new(1.0, theme::border()))
        .corner_radius(8.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            if !label.is_empty() || run.is_some() {
                Frame::new()
                    .inner_margin(Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            widgets::text(ui, label, theme::semibold(11.5), theme::text_dim());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(n) = run
                                    && widgets::button_sized(
                                        ui,
                                        ButtonKind::Accent,
                                        "▶  Try it",
                                        None,
                                        26.0,
                                    )
                                    .on_hover_text("Open this example in the editor and run it")
                                    .clicked()
                                {
                                    act(bus, AcademyAction::TryIt(n));
                                }
                                if widgets::link(ui, "Copy").clicked() {
                                    ui.ctx().copy_text(code.to_owned());
                                }
                            });
                        });
                    });
                let r = ui.min_rect();
                ui.painter()
                    .hline(r.x_range(), r.bottom(), Stroke::new(1.0, theme::border()));
            }
            Frame::new()
                .inner_margin(Margin::symmetric(14, 12))
                .show(ui, |ui| {
                    ScrollArea::horizontal().id_salt(id).show(ui, |ui| {
                        ui.add(egui::Label::new(code_job(code, hl, &theme::mono(13.0))).extend());
                    });
                });
        });
}

fn example(
    ui: &mut Ui,
    piece: usize,
    n: usize,
    e: &Example,
    hl: &[Vec<Highlight>],
    bus: &mut CommandBus,
) {
    code_box(ui, ("example", piece), &e.lang, &e.code, hl, Some(n), bus);
    if let Some(out) = &e.output {
        Frame::new()
            .fill(theme::bg_editor())
            .stroke(Stroke::new(1.0, theme::border()))
            .corner_radius(CornerRadius {
                nw: 0,
                ne: 0,
                sw: 8,
                se: 8,
            })
            .inner_margin(Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                widgets::text(ui, "OUTPUT", theme::semibold(10.5), theme::text_dim());
                ui.add_space(4.0);
                ScrollArea::horizontal()
                    .id_salt(("output", piece))
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(out)
                                    .font(theme::mono(12.5))
                                    .color(theme::text()),
                            )
                            .extend(),
                        );
                    });
            });
    }
    ui.add_space(6.0);
}

fn quiz(ui: &mut Ui, qs: &[(usize, Question)], r: &Reading, bus: &mut CommandBus) {
    ui.add_space(6.0);
    Frame::new()
        .fill(theme::bg_card())
        .stroke(Stroke::new(1.0, theme::accent_tint(110)))
        .corner_radius(10.0)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let answered = qs.iter().filter(|(n, _)| r.answers.contains_key(n)).count();
            let right = qs
                .iter()
                .filter(|(n, q)| r.answers.get(n) == Some(&q.answer))
                .count();
            ui.horizontal(|ui| {
                widgets::text(
                    ui,
                    "Check yourself",
                    theme::semibold(15.0),
                    theme::text_emphasis(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if answered > 0 {
                        widgets::text(
                            ui,
                            format!("{right} of {} right", qs.len()),
                            theme::semibold(12.5),
                            if right == qs.len() {
                                theme::success()
                            } else {
                                theme::text_secondary()
                            },
                        );
                    }
                });
            });
            ui.add_space(6.0);
            for (qi, (n, q)) in qs.iter().enumerate() {
                if qi > 0 {
                    ui.add_space(10.0);
                }
                spans(
                    ui,
                    &daedalus_core::academy::markdown::inline(&format!("{}. {}", qi + 1, q.prompt)),
                    14.0,
                    theme::text_emphasis(),
                );
                ui.add_space(4.0);
                let chosen = r.answers.get(n).copied();
                for (oi, o) in q.options.iter().enumerate() {
                    if option_row(ui, oi, o, chosen, q.answer).clicked() && chosen.is_none() {
                        act(
                            bus,
                            AcademyAction::Answer {
                                question: *n,
                                choice: oi,
                            },
                        );
                    }
                }
                if let Some(c) = chosen {
                    let (text, color) = if c == q.answer {
                        ("Right.", theme::success())
                    } else {
                        ("Not quite.", theme::error())
                    };
                    ui.horizontal_wrapped(|ui| {
                        widgets::text(ui, text, theme::semibold(13.0), color);
                        if !q.explain.is_empty() {
                            spans(
                                ui,
                                &daedalus_core::academy::markdown::inline(&q.explain),
                                13.0,
                                theme::text_secondary(),
                            );
                        }
                    });
                }
            }
        });
    ui.add_space(6.0);
}

fn option_row(
    ui: &mut Ui,
    i: usize,
    text: &str,
    chosen: Option<usize>,
    answer: usize,
) -> egui::Response {
    let letter = (b'A' + i as u8) as char;
    let font = theme::ui_font(13.5);
    let galley = ui.painter().layout(
        text.to_owned(),
        font.clone(),
        theme::text(),
        ui.available_width() - 60.0,
    );
    let h = galley.size().y.max(18.0) + 14.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    labelled(&resp, text);
    let (bg, stroke) = match chosen {
        Some(_) if i == answer => (theme::success().gamma_multiply(0.18), theme::success()),
        Some(c) if c == i => (theme::error().gamma_multiply(0.18), theme::error()),
        None if resp.hovered() => (theme::hover(), theme::accent_tint(160)),
        _ => (theme::bg_editor(), theme::border()),
    };
    let p = ui.painter();
    p.rect(
        rect.shrink2(vec2(0.0, 2.0)),
        6.0,
        bg,
        Stroke::new(1.0, stroke),
        egui::StrokeKind::Inside,
    );
    p.text(
        pos2(rect.left() + 14.0, rect.center().y),
        Align2::LEFT_CENTER,
        letter,
        theme::semibold(13.0),
        theme::text_dim(),
    );
    p.galley(
        pos2(rect.left() + 36.0, rect.center().y - galley.size().y / 2.0),
        galley,
        theme::text(),
    );
    if chosen.is_none() {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

// ---- Markdown ----------------------------------------------------------------

fn spans(ui: &mut Ui, spans: &[Span], size: f32, color: Color32) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        for s in spans {
            match s {
                Span::Text(t) => {
                    ui.label(RichText::new(t).font(theme::ui_font(size)).color(color));
                }
                Span::Bold(t) => {
                    ui.label(
                        RichText::new(t)
                            .font(theme::semibold(size))
                            .color(theme::text_emphasis()),
                    );
                }
                Span::Italic(t) => {
                    ui.label(
                        RichText::new(t)
                            .font(theme::ui_font(size))
                            .italics()
                            .color(color),
                    );
                }
                Span::Code(t) => {
                    ui.label(
                        RichText::new(t)
                            .font(theme::mono(size - 1.0))
                            .color(theme::accent())
                            .background_color(theme::bg_button()),
                    );
                }
                Span::Math(t) => {
                    ui.label(
                        RichText::new(t)
                            .font(theme::mono(size - 1.0))
                            .color(theme::accent()),
                    );
                }
                Span::Link { text, url } => {
                    ui.hyperlink_to(
                        RichText::new(text)
                            .font(theme::ui_font(size))
                            .color(theme::info()),
                        url,
                    );
                }
            }
        }
    });
}

fn plain(spans: &[Span]) -> String {
    spans
        .iter()
        .map(|s| match s {
            Span::Text(t) | Span::Bold(t) | Span::Italic(t) | Span::Code(t) | Span::Math(t) => {
                t.as_str()
            }
            Span::Link { text, .. } => text.as_str(),
        })
        .collect()
}

fn block(ui: &mut Ui, b: &Block) {
    match b {
        Block::Heading { level, text } => {
            ui.add_space(match level {
                1 => 2.0,
                2 => 14.0,
                _ => 8.0,
            });
            let size = match level {
                1 => 28.0,
                2 => 20.0,
                _ => 16.0,
            };
            wrapped(
                ui,
                plain(text),
                theme::semibold(size),
                theme::text_emphasis(),
            );
            if *level == 1 {
                ui.add_space(4.0);
            }
        }
        Block::Paragraph(s) => spans(ui, s, 14.5, theme::text()),
        Block::List { ordered, items } => {
            for (i, item) in items.iter().enumerate() {
                ui.horizontal(|ui| {
                    let mark = if *ordered {
                        format!("{}.", i + 1)
                    } else {
                        "•".to_owned()
                    };
                    let (r, _) = ui.allocate_exact_size(vec2(24.0, 20.0), Sense::hover());
                    ui.painter().text(
                        r.right_top() + vec2(-8.0, 1.0),
                        Align2::RIGHT_TOP,
                        mark,
                        theme::ui_font(14.0),
                        theme::text_dim(),
                    );
                    ui.vertical(|ui| spans(ui, item, 14.5, theme::text()));
                });
            }
        }
        Block::Quote(s) => {
            Frame::new()
                .fill(theme::accent_tint(22))
                .corner_radius(6.0)
                .inner_margin(Margin {
                    left: 16,
                    right: 12,
                    top: 10,
                    bottom: 10,
                })
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    let top = ui.cursor().top();
                    spans(ui, s, 14.0, theme::text());
                    let r = ui.min_rect();
                    ui.painter().vline(
                        r.left() - 10.0,
                        (top - 4.0)..=(r.bottom() + 4.0),
                        Stroke::new(3.0, theme::accent()),
                    );
                });
        }
        Block::Table { header, rows } => table(ui, header, rows),
        Block::Code { text, .. } => {
            ui.label(RichText::new(text).font(theme::mono(13.0)));
        }
        Block::Math(text) => {
            ui.label(
                RichText::new(text)
                    .font(theme::mono(13.0))
                    .color(theme::accent()),
            );
        }
        Block::Rule => widgets::hairline(ui),
        // Figures need their tutorial: drawn by `pieces`.
        Block::Image { .. } => {}
    }
}

/// Rasterized figures by (SVG bytes address, pixel width).
#[derive(Clone, Default)]
struct FigureCache(std::collections::HashMap<(usize, u32), Option<egui::TextureHandle>>);

/// A tutorial figure: its SVG, at most its natural width, with the alt text
/// as caption (and as the screen-reader name).
fn figure(ui: &mut Ui, tutorial: &str, src: &str, alt: &str) {
    let Some(bytes) = daedalus_core::academy::library::asset(tutorial, src) else {
        wrapped(
            ui,
            format!("[missing figure: {src}]"),
            theme::ui_font(12.5),
            theme::text_dim(),
        );
        return;
    };
    let Some((w, h)) = icons::figure_size(bytes) else {
        return;
    };
    ui.add_space(6.0);
    let width = w.min(ui.available_width()).max(1.0);
    let size = vec2(width, h * width / w);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, alt));
    let ctx = ui.ctx().clone();
    let px = (width * ctx.pixels_per_point()).round().clamp(1.0, 4096.0) as u32;
    let key = (bytes.as_ptr() as usize, px);
    let id = egui::Id::unique("academy_figure_cache");
    let cached = ctx.data(|d| {
        d.get_temp::<FigureCache>(id)
            .and_then(|c| c.0.get(&key).cloned())
    });
    let tex = cached.unwrap_or_else(|| {
        let tex = icons::rasterize_figure(bytes, px).map(|img| {
            ctx.load_texture(
                format!("figure:{tutorial}/{src}@{px}"),
                img,
                egui::TextureOptions::LINEAR,
            )
        });
        ctx.data_mut(|d| {
            d.get_temp_mut_or_default::<FigureCache>(id)
                .0
                .insert(key, tex.clone())
        });
        tex
    });
    if let Some(tex) = tex {
        let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
        ui.painter().image(tex.id(), rect, uv, Color32::WHITE);
    }
    if !alt.is_empty() {
        wrapped(ui, alt, theme::ui_font(12.5), theme::text_secondary());
    }
    ui.add_space(6.0);
}

fn table(ui: &mut Ui, header: &[Vec<Span>], rows: &[Vec<Vec<Span>>]) {
    let cols = header
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));
    if cols == 0 {
        return;
    }
    Frame::new()
        .stroke(Stroke::new(1.0, theme::border()))
        .corner_radius(8.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let col_w = ui.available_width() / cols as f32;
            let row_ui = |ui: &mut Ui, cells: &[Vec<Span>], head: bool, stripe: bool| {
                let top = ui.cursor().top();
                let fill = if head {
                    theme::bg_bar()
                } else if stripe {
                    theme::bg_card()
                } else {
                    Color32::TRANSPARENT
                };
                let bg = ui.painter().add(egui::Shape::Noop);
                ui.horizontal_top(|ui| {
                    for c in 0..cols {
                        ui.allocate_ui_with_layout(
                            vec2(col_w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                Frame::new().inner_margin(Margin::symmetric(12, 7)).show(
                                    ui,
                                    |ui| {
                                        ui.set_width(col_w - 24.0);
                                        let cell =
                                            cells.get(c).map(Vec::as_slice).unwrap_or_default();
                                        if head {
                                            wrapped(
                                                ui,
                                                plain(cell),
                                                theme::semibold(13.0),
                                                theme::text_emphasis(),
                                            );
                                        } else {
                                            spans(ui, cell, 13.5, theme::text());
                                        }
                                    },
                                );
                            },
                        );
                    }
                });
                let r = Rect::from_min_max(
                    pos2(ui.min_rect().left(), top),
                    pos2(ui.min_rect().right(), ui.cursor().top()),
                );
                ui.painter().set(bg, egui::Shape::rect_filled(r, 0.0, fill));
            };
            if !header.is_empty() {
                row_ui(ui, header, true, false);
            }
            for (i, r) in rows.iter().enumerate() {
                row_ui(ui, r, false, i % 2 == 1);
            }
        });
}

// ---- The tool window beside the editor ------------------------------------------

/// The Academy tool window: the open chapter (or a way to the library).
pub fn show(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let a = &state.academy;
    let full = ui.available_rect_before_wrap();
    let bar = Rect::from_min_size(full.min, vec2(full.width(), 36.0));
    ui.painter().rect_filled(bar, 0.0, theme::bg_bar());
    ui.painter().hline(
        bar.x_range(),
        bar.bottom() - 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let mut bui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(bar.shrink2(vec2(10.0, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let title = a
        .open()
        .map_or("Academy".to_owned(), |(t, _)| t.title.clone());
    widgets::text(
        &mut bui,
        title,
        theme::semibold(13.0),
        theme::text_emphasis(),
    );
    bui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        if widgets::link(ui, "Open in Library").clicked() {
            act(bus, AcademyAction::ShowLibrary);
        }
    });
    let body = Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max);
    let mut ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(body)
            .layout(Layout::top_down(Align::Min)),
    );
    let Some(r) = &a.reading else {
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            wrapped(
                ui,
                "Pick a tutorial in the library.",
                theme::ui_font(13.0),
                theme::text_dim(),
            );
            ui.add_space(8.0);
            if widgets::button(ui, ButtonKind::Accent, "Open the Library").clicked() {
                act(bus, AcademyAction::ShowLibrary);
            }
        });
        return;
    };
    let Some(t) = a.tutorials.get(r.tutorial) else {
        return;
    };
    ScrollArea::vertical()
        .id_salt(("academy_side", r.tutorial, r.chapter))
        .auto_shrink(false)
        .show(&mut ui, |ui| {
            Frame::new().inner_margin(Margin::same(16)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                chapter_page(ui, t, r, false, bus);
            });
        });
}
