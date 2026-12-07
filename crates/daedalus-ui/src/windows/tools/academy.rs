//! Daedalus Academy windows (Academy edition only).
//!
//! - [`show`]: the Academy tool window beside the editor: the open lesson
//!   (stage navigator, theory, progressive hints, Check, reference diff),
//!   Educator Studio when the project is a course folder, or the catalog.
//! - [`home`]: the Welcome screen's Academy home: Resume Learning, the course
//!   catalog and the local skill tree.

use daedalus_core::academy::markdown::{self, Block, Span};
use daedalus_core::academy_state::{AcademyAction, COURSE_LANGUAGES};
use daedalus_core::{AppState, Command, CommandBus, WindowId};
use egui::{
    Align, Align2, Frame, Layout, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2,
};

use crate::theme;
use crate::widgets::{self, ButtonKind};

const BAR_H: f32 = 34.0;
const ACTIONS_H: f32 = 52.0;

fn act(bus: &mut CommandBus, a: AcademyAction) {
    bus.push(Command::Academy(a));
}

fn label(ui: &mut Ui, text: impl Into<String>, size: f32, color: egui::Color32) {
    ui.add(
        egui::Label::new(
            RichText::new(text.into())
                .font(theme::ui_font(size))
                .color(color),
        )
        .wrap(),
    );
}

fn heading(ui: &mut Ui, text: &str, size: f32) {
    widgets::text(ui, text, theme::semibold(size), theme::text_emphasis());
}

/// The tool window.
pub fn show(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let full = ui.available_rect_before_wrap();
    let p = ui.painter().clone();
    let bar = Rect::from_min_size(full.min, vec2(full.width(), BAR_H));
    p.rect_filled(bar, 0.0, theme::bg_bar());
    p.hline(
        bar.x_range(),
        bar.bottom() - 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let a = &state.academy;
    let title = if a.lesson.is_some() {
        "Lesson"
    } else if a.studio.is_some() {
        "Educator Studio"
    } else {
        "Academy"
    };
    p.text(
        pos2(bar.left() + 12.0, bar.center().y),
        Align2::LEFT_CENTER,
        title,
        theme::semibold(13.0),
        theme::accent(),
    );
    let r = Rect::from_center_size(pos2(bar.right() - 16.0, bar.center().y), vec2(22.0, 22.0));
    let hide = ui
        .interact(r, ui.scope_id().with("academy_hide"), Sense::click())
        .on_hover_text("Hide");
    if hide.hovered() {
        p.rect_filled(r, 3.0, theme::hover());
    }
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        "–",
        theme::ui_font(13.0),
        theme::text_secondary(),
    );
    if hide.clicked() {
        bus.push(Command::CloseWindow(WindowId::Academy));
    }
    if !a.loaded {
        act(bus, AcademyAction::Refresh);
    }

    let body = Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max);
    if a.new_course.is_some() {
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(vec2(16.0, 12.0))));
        new_course_form(&mut ui, state, bus);
    } else if a.lesson.is_some() {
        lesson(ui, body, state, bus);
    } else if a.studio.is_some() {
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(vec2(16.0, 12.0))));
        studio(&mut ui, state, bus);
    } else {
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(body.shrink2(vec2(16.0, 12.0))));
        ScrollArea::vertical()
            .id_salt("academy_catalog")
            .auto_shrink([false, false])
            .show(&mut ui, |ui| {
                catalog(ui, state, bus, false);
            });
    }
    ui.allocate_rect(full, Sense::hover());
}

// ---- Lesson ---------------------------------------------------------------

fn lesson(ui: &mut Ui, body: Rect, state: &AppState, bus: &mut CommandBus) {
    let a = &state.academy;
    let (Some(l), Some((course, stage))) = (&a.lesson, a.lesson_stage()) else {
        return;
    };
    let actions = Rect::from_min_max(pos2(body.left(), body.bottom() - ACTIONS_H), body.max);
    let top = Rect::from_min_max(body.min, pos2(body.right(), actions.top()));
    let mut ui_top = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(top.shrink2(vec2(16.0, 10.0)))
            .layout(Layout::top_down(Align::Min)),
    );
    let ui_t = &mut ui_top;
    widgets::text(ui_t, &course.title, theme::ui_font(12.0), theme::text_dim());
    heading(ui_t, &stage.title, 17.0);
    ui_t.add_space(6.0);
    // Stage navigator: Stage 1 → N.
    ui_t.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
        for (i, s) in course.stages.iter().enumerate() {
            let done = a.is_done(&course.id, &s.id);
            let text = if done {
                format!("{} ✓", i + 1)
            } else {
                format!("{}", i + 1)
            };
            let current = i == l.stage;
            let resp = widgets::filter_chip(ui, &text, current).on_hover_text(&s.title);
            if resp.clicked() && !current {
                act(bus, AcademyAction::Stage(i));
            }
            if i + 1 < course.stages.len() {
                widgets::text(ui, "→", theme::ui_font(11.0), theme::text_dim());
            }
        }
    });
    ui_t.add_space(4.0);
    widgets::hairline(ui_t);
    ScrollArea::vertical()
        .id_salt(("academy_theory", &course.id, &stage.id))
        .auto_shrink([false, false])
        .show(ui_t, |ui| {
            ui.set_width(ui.available_width());
            render_markdown(ui, &stage.theory);
            ui.add_space(10.0);
            if !stage.hints.is_empty() {
                widgets::hairline(ui);
                ui.add_space(6.0);
                heading(ui, "Hints", 14.0);
                for (i, h) in stage.hints.iter().take(l.hints).enumerate() {
                    ui.add_space(4.0);
                    widgets::card(ui, egui::Margin::same(10), |ui| {
                        ui.set_width(ui.available_width());
                        label(
                            ui,
                            format!("Hint {}: {h}", i + 1),
                            13.0,
                            theme::text_secondary(),
                        );
                    });
                }
                ui.add_space(6.0);
                if l.hints < stage.hints.len() {
                    let text = format!("Show hint {} of {}", l.hints + 1, stage.hints.len());
                    if widgets::link(ui, &text).clicked() {
                        act(bus, AcademyAction::NextHint);
                    }
                } else {
                    label(
                        ui,
                        "No more hints. Compare with the reference if you are stuck.",
                        12.0,
                        theme::text_dim(),
                    );
                }
            }
            ui.add_space(16.0);
        });

    // Action bar.
    let p = ui.painter();
    p.rect_filled(actions, 0.0, theme::bg_bar());
    p.hline(
        actions.x_range(),
        actions.top() + 0.5,
        Stroke::new(1.0, theme::border()),
    );
    let mut ui_b = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(actions.shrink2(vec2(12.0, 10.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let ui_b = &mut ui_b;
    ui_b.spacing_mut().item_spacing.x = 8.0;
    let check_label = if a.checking { "Checking…" } else { "Check" };
    if widgets::button(ui_b, ButtonKind::Accent, check_label)
        .on_hover_text("Run the stage's tests")
        .clicked()
        && !a.checking
    {
        act(bus, AcademyAction::Check);
    }
    if widgets::button(ui_b, ButtonKind::Secondary, "Reference diff")
        .on_hover_text("Compare the active file with the reference solution")
        .clicked()
    {
        act(bus, AcademyAction::ReferenceDiff);
    }
    let passed = a.is_done(&course.id, &stage.id);
    if l.stage + 1 < course.stages.len()
        && widgets::button(
            ui_b,
            if passed {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            },
            "Next →",
        )
        .on_hover_text(if passed {
            "Next stage"
        } else {
            "Next stage (this one is not passed yet)"
        })
        .clicked()
    {
        act(bus, AcademyAction::Stage(l.stage + 1));
    }
    match l.result {
        Some(true) => widgets::text(ui_b, "✓ Passed", theme::semibold(13.0), theme::success()),
        Some(false) => widgets::text(ui_b, "Not yet", theme::semibold(13.0), theme::error()),
        None => widgets::text(ui_b, "", theme::ui_font(12.0), theme::text_dim()),
    };
}

// ---- Catalog and home -----------------------------------------------------

/// Index of the first stage not passed (or the last one).
fn next_stage(state: &AppState, course: &daedalus_core::academy::Course) -> usize {
    course
        .stages
        .iter()
        .position(|s| !state.academy.is_done(&course.id, &s.id))
        .unwrap_or(course.stages.len().saturating_sub(1))
}

fn progress_bar(ui: &mut Ui, done: usize, total: usize, width: f32) {
    let (r, _) = ui.allocate_exact_size(vec2(width, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 3.0, theme::bg_button());
    if total > 0 && done > 0 {
        let w = r.width() * (done as f32 / total as f32).min(1.0);
        p.rect_filled(
            Rect::from_min_size(r.min, vec2(w, r.height())),
            3.0,
            theme::accent(),
        );
    }
}

fn catalog(ui: &mut Ui, state: &AppState, bus: &mut CommandBus, wide: bool) {
    let a = &state.academy;
    ui.spacing_mut().item_spacing.y = 8.0;
    if let Some((course_id, stage_id)) = &a.resume
        && let Some(course) = a
            .entries
            .iter()
            .map(|e| &e.course)
            .find(|c| &c.id == course_id)
    {
        let stage = course
            .stages
            .iter()
            .find(|s| &s.id == stage_id)
            .map_or("", |s| s.title.as_str());
        widgets::card(ui, egui::Margin::same(12), |ui| {
            ui.set_width(ui.available_width());
            widgets::text(
                ui,
                "Resume learning",
                theme::semibold(13.0),
                theme::accent(),
            );
            label(
                ui,
                format!("{} · {stage}", course.title),
                13.0,
                theme::text_emphasis(),
            );
            if widgets::button(ui, ButtonKind::Accent, "Resume").clicked() {
                act(bus, AcademyAction::Resume);
            }
        });
    }
    heading(ui, "Course catalog", if wide { 18.0 } else { 15.0 });
    if a.entries.is_empty() && a.loaded {
        label(ui, "No courses found.", 13.0, theme::text_secondary());
    }
    for e in &a.entries {
        let c = &e.course;
        let done = a
            .done
            .get(&c.id)
            .map_or(0, |d| c.stages.iter().filter(|s| d.contains(&s.id)).count());
        widgets::card(ui, egui::Margin::same(12), |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                widgets::text(ui, &c.title, theme::semibold(14.0), theme::text_emphasis());
                widgets::chip(ui, &c.language);
                if matches!(e.source, daedalus_core::academy::Source::Installed(_)) {
                    widgets::chip(ui, "installed");
                }
            });
            if !c.summary.is_empty() {
                label(ui, &c.summary, 12.5, theme::text_secondary());
            }
            ui.horizontal(|ui| {
                progress_bar(ui, done, c.stages.len(), 120.0);
                widgets::text(
                    ui,
                    format!("{done} / {} stages", c.stages.len()),
                    theme::ui_font(12.0),
                    theme::text_dim(),
                );
            });
            let label = if done == 0 {
                "Start"
            } else if done == c.stages.len() {
                "Review"
            } else {
                "Continue"
            };
            let stage = if done == c.stages.len() {
                0
            } else {
                next_stage(state, c)
            };
            if widgets::button(
                ui,
                if done == 0 {
                    ButtonKind::Accent
                } else {
                    ButtonKind::Secondary
                },
                label,
            )
            .clicked()
            {
                act(
                    bus,
                    AcademyAction::Start {
                        course: c.id.clone(),
                        stage,
                    },
                );
            }
        });
    }
    for err in &a.errors {
        label(ui, err, 12.0, theme::error());
    }
    ui.add_space(4.0);
    heading(ui, "Install a course", 14.0);
    ui.horizontal(|ui| {
        let w = (ui.available_width() - 90.0).max(120.0);
        if let Some(p) = widgets::text_input(
            ui,
            "academy_import",
            &a.import_path,
            w,
            "Path to a .dacademy file",
            true,
        ) {
            act(bus, AcademyAction::SetImportPath(p));
        }
        if widgets::button(ui, ButtonKind::Secondary, "Install").clicked() {
            act(bus, AcademyAction::Import);
        }
    });
    if widgets::link(ui, "Write your own course (Educator Studio)…").clicked() {
        act(bus, AcademyAction::NewCourseForm);
    }
}

fn skill_tree(ui: &mut Ui, state: &AppState) {
    let a = &state.academy;
    heading(ui, "Skill tree", 18.0);
    if a.mastery.is_empty() {
        label(
            ui,
            "Your concepts appear here as you check stages.",
            13.0,
            theme::text_secondary(),
        );
        return;
    }
    if let Some(i) = &a.imported {
        label(
            ui,
            format!(
                "Includes your Daedalus Learn history ({} tasks, {} checks).",
                i.tasks, i.attempts
            ),
            12.0,
            theme::text_dim(),
        );
    }
    for m in a.mastery.iter().take(24) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(150.0, 18.0), Sense::hover());
            ui.painter().text(
                r.left_center(),
                Align2::LEFT_CENTER,
                &m.concept,
                theme::ui_font(12.5),
                theme::text_emphasis(),
            );
            progress_bar(ui, m.solved as usize, m.tried.max(1) as usize, 120.0);
            let mut tail = format!("{}/{}", m.solved, m.tried);
            if let Some((mistake, n)) = &m.stumble {
                tail.push_str(&format!(" · stumbled {n}× ({mistake})"));
            }
            widgets::text(ui, tail, theme::ui_font(11.5), theme::text_dim());
        });
    }
}

/// The Welcome screen's right column in Daedalus Academy.
pub fn home(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    if !state.academy.loaded {
        act(bus, AcademyAction::Refresh);
    }
    ScrollArea::vertical()
        .id_salt("academy_home")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            catalog(ui, state, bus, true);
            ui.add_space(12.0);
            skill_tree(ui, state);
            ui.add_space(12.0);
        });
}

// ---- Educator Studio ------------------------------------------------------

fn new_course_form(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let Some(f) = &state.academy.new_course else {
        return;
    };
    ui.spacing_mut().item_spacing.y = 8.0;
    heading(ui, "New Academy course", 16.0);
    label(
        ui,
        "A course is a project folder: course.toml, then stages/<id>/ with theory.md, the learner's files/, \
         the reference solution/ and hidden/ verification tests.",
        12.5,
        theme::text_secondary(),
    );
    let w = ui.available_width().min(360.0);
    if let Some(t) = widgets::labelled_input(ui, "Title", &f.title, w, None, false) {
        act(bus, AcademyAction::SetNewTitle(t));
    }
    widgets::field_label(ui, "Language");
    let options: Vec<(&str, bool)> = COURSE_LANGUAGES
        .iter()
        .map(|l| (*l, *l == f.language))
        .collect();
    if let Some(i) = widgets::dropdown(ui, "academy_new_lang", &f.language, w - 12.0, &options) {
        act(
            bus,
            AcademyAction::SetNewLanguage(COURSE_LANGUAGES[i].to_owned()),
        );
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if widgets::button(ui, ButtonKind::Accent, "Create").clicked() {
            act(bus, AcademyAction::CreateCourse);
        }
        if widgets::button(ui, ButtonKind::Secondary, "Cancel").clicked() {
            act(bus, AcademyAction::Refresh);
            bus.push(Command::CloseWindow(WindowId::Academy));
        }
    });
}

fn studio(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let Some(s) = &state.academy.studio else {
        return;
    };
    ScrollArea::vertical().id_salt("academy_studio").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        ui.set_width(ui.available_width());
        heading(ui, if s.title.is_empty() { "Course" } else { &s.title }, 16.0);
        if let Some(p) = &s.problem {
            label(ui, format!("Not a valid course yet: {p}"), 12.5, theme::error());
        } else {
            widgets::text(ui, format!("{} · {} stages", s.language, s.stages.len()), theme::ui_font(12.0), theme::text_dim());
        }
        widgets::hairline(ui);
        heading(ui, "Stages", 14.0);
        for (i, (id, title)) in s.stages.iter().enumerate() {
            if widgets::nav_item(ui, &format!("{}. {title}  ({id})", i + 1), i == s.selected, false).clicked() {
                act(bus, AcademyAction::SelectStudioStage(i));
            }
        }
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 100.0).max(120.0);
            if let Some(t) = widgets::text_input(ui, "academy_stage_title", &s.stage_title, w, "New stage title", false) {
                act(bus, AcademyAction::SetStageTitle(t));
            }
            if widgets::button(ui, ButtonKind::Secondary, "Add stage").clicked() {
                act(bus, AcademyAction::AddStage);
            }
        });
        widgets::hairline(ui);
        heading(ui, "Answer placeholders", 14.0);
        label(
            ui,
            "Select the answer in a file under stages/<stage>/files/, then mark it: the learner sees a TODO \
             comment, the original becomes the stage's reference.",
            12.5,
            theme::text_secondary(),
        );
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 130.0).max(120.0);
            if let Some(h) = widgets::text_input(ui, "academy_hint", &s.hint, w, "TODO text (optional)", false) {
                act(bus, AcademyAction::SetPlaceholderHint(h));
            }
            if widgets::button(ui, ButtonKind::Accent, "Mark selection").clicked() {
                act(bus, AcademyAction::MarkPlaceholder);
            }
        });
        widgets::hairline(ui);
        heading(ui, "Hidden verification tests", 14.0);
        let stage = s.stages.get(s.selected).map_or("—", |(id, _)| id.as_str());
        label(
            ui,
            format!("Files in stages/{stage}/hidden/ are copied into the learner's project only while Check runs."),
            12.5,
            theme::text_secondary(),
        );
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 100.0).max(120.0);
            if let Some(n) =
                widgets::text_input(ui, "academy_hidden", &s.hidden_name, w, "tests/check_stage.rs", true)
            {
                act(bus, AcademyAction::SetHiddenName(n));
            }
            if widgets::button(ui, ButtonKind::Secondary, "New file").clicked() {
                act(bus, AcademyAction::NewHidden);
            }
        });
        widgets::hairline(ui);
        heading(ui, "Package", 14.0);
        label(ui, "Export checks the course and writes <id>.dacademy next to course.toml.", 12.5, theme::text_secondary());
        if widgets::button(ui, ButtonKind::Primary, "Export .dacademy").clicked() {
            act(bus, AcademyAction::Export);
        }
    });
}

// ---- Theory pages -----------------------------------------------------------

fn spans(ui: &mut Ui, spans: &[Span], size: f32, color: egui::Color32) {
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
                            .color(theme::text_emphasis())
                            .background_color(theme::bg_button()),
                    );
                }
                Span::Math(t) => {
                    ui.label(
                        RichText::new(t)
                            .font(theme::mono(size - 1.0))
                            .color(theme::accent()),
                    )
                    .on_hover_text("Math (LaTeX source)");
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

/// Draw a theory page.
pub fn render_markdown(ui: &mut Ui, src: &str) {
    ui.spacing_mut().item_spacing.y = 6.0;
    for block in markdown::parse(src) {
        match block {
            Block::Heading { level, text } => {
                ui.add_space(if level <= 2 { 6.0 } else { 2.0 });
                let size = match level {
                    1 => 19.0,
                    2 => 16.0,
                    _ => 14.0,
                };
                ui.horizontal_wrapped(|ui| {
                    for s in &text {
                        let t = match s {
                            Span::Text(t)
                            | Span::Bold(t)
                            | Span::Italic(t)
                            | Span::Code(t)
                            | Span::Math(t) => t,
                            Span::Link { text, .. } => text,
                        };
                        ui.label(
                            RichText::new(t)
                                .font(theme::semibold(size))
                                .color(theme::text_emphasis()),
                        );
                    }
                });
            }
            Block::Paragraph(s) => spans(ui, &s, 13.5, theme::text_secondary()),
            Block::List { ordered, items } => {
                for (i, item) in items.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let mark = if ordered {
                            format!("{}.", i + 1)
                        } else {
                            "•".to_owned()
                        };
                        let (r, _) = ui.allocate_exact_size(vec2(20.0, 18.0), Sense::hover());
                        ui.painter().text(
                            r.right_top() + vec2(-6.0, 1.0),
                            Align2::RIGHT_TOP,
                            mark,
                            theme::ui_font(13.0),
                            theme::text_dim(),
                        );
                        ui.vertical(|ui| spans(ui, item, 13.5, theme::text_secondary()));
                    });
                }
            }
            Block::Quote(s) => {
                Frame::new()
                    .inner_margin(egui::Margin {
                        left: 10,
                        right: 4,
                        top: 2,
                        bottom: 2,
                    })
                    .stroke(Stroke::NONE)
                    .show(ui, |ui| {
                        let top = ui.cursor().top();
                        spans(ui, &s, 13.0, theme::text_dim());
                        let bottom = ui.min_rect().bottom();
                        let x = ui.min_rect().left() - 8.0;
                        ui.painter().vline(
                            x,
                            top..=bottom,
                            Stroke::new(3.0, theme::accent_tint(120)),
                        );
                    });
            }
            Block::Code { text, .. } => {
                Frame::new()
                    .fill(theme::bg_bar())
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ScrollArea::horizontal()
                            .id_salt(("academy_code", &text))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&text)
                                            .font(theme::mono(12.5))
                                            .color(theme::text_emphasis()),
                                    )
                                    .extend(),
                                );
                            });
                    });
            }
            Block::Math(text) => {
                Frame::new()
                    .fill(theme::bg_bar())
                    .corner_radius(6.0)
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        widgets::text(
                            ui,
                            "math (LaTeX source)",
                            theme::ui_font(10.5),
                            theme::text_dim(),
                        );
                        ui.label(
                            RichText::new(&text)
                                .font(theme::mono(13.0))
                                .color(theme::accent()),
                        );
                    });
            }
            Block::Rule => widgets::hairline(ui),
        }
    }
}
