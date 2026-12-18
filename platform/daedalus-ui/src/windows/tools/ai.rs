//! AI Assistant tool window (right; Tools › AI Assistant, Ctrl+Alt+I):
//! a prompt box, Explain Selection / Explain Error, the streamed answer
//! with Insert / Copy. Local models only and off by default: until the
//! user turns it on in Settings › AI the window only explains that.
//! Also the Test connection part of Settings › AI Assistant (local).

use daedalus_core::ai_state::AiAction;
use daedalus_core::settings::SettingsPage;
use daedalus_core::{AppState, Command, CommandBus, WindowId};
use egui::{Align2, Key, Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, Ui, pos2, vec2};

use crate::theme;
use crate::widgets::{self, ButtonKind};

const BAR_H: f32 = 34.0;

fn act(bus: &mut CommandBus, a: AiAction) {
    bus.push(Command::Ai(a));
}

fn wrapped(ui: &mut Ui, text: &str, size: f32, color: egui::Color32) {
    ui.add(egui::Label::new(RichText::new(text).font(theme::ui_font(size)).color(color)).wrap());
}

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
    p.text(
        pos2(bar.left() + 12.0, bar.center().y),
        Align2::LEFT_CENTER,
        "AI Assistant",
        theme::semibold(13.0),
        theme::accent(),
    );
    let hide = Rect::from_center_size(pos2(bar.right() - 16.0, bar.center().y), vec2(22.0, 22.0));
    let resp = ui
        .interact(hide, ui.scope_id().with("ai_hide"), Sense::click())
        .on_hover_text("Hide");
    if resp.hovered() {
        ui.painter().rect_filled(hide, 3.0, theme::hover());
    }
    ui.painter().text(
        hide.center(),
        Align2::CENTER_CENTER,
        "–",
        theme::ui_font(13.0),
        theme::text_secondary(),
    );
    if resp.clicked() {
        bus.push(Command::CloseWindow(WindowId::Ai));
    }

    let body = Rect::from_min_max(pos2(full.left(), bar.bottom()), full.max);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(body.shrink2(vec2(14.0, 10.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let ui = &mut child;
    ui.spacing_mut().item_spacing.y = 6.0;
    let ai = &state.ai;
    let cfg = &state.config.ai;

    if !cfg.enabled {
        ui.add_space(10.0);
        widgets::text(
            ui,
            "The AI assistant is off",
            theme::semibold(14.0),
            theme::text_emphasis(),
        );
        wrapped(
            ui,
            "It works only with a model server on this computer (Ollama, llama.cpp or another \
             OpenAI-compatible local server). Nothing is sent anywhere else, and nothing is sent \
             until you turn it on and ask.",
            13.0,
            theme::text(),
        );
        ui.add_space(6.0);
        if widgets::button(ui, ButtonKind::Accent, "Open Settings › AI…").clicked() {
            bus.push(Command::ShowSettingsPage(SettingsPage::Ai));
        }
        if let Some(e) = &ai.error
            && !e.starts_with("AI is off")
        {
            wrapped(ui, e, 12.0, theme::error());
        }
        return;
    }

    let width = ui.available_width();
    let model = if cfg.model.trim().is_empty() {
        "first listed model"
    } else {
        cfg.model.trim()
    };
    // Model on its own line, the local endpoint under it.
    widgets::text(
        ui,
        widgets::elide(ui, model, theme::semibold(12.0), width),
        theme::semibold(12.0),
        theme::text_secondary(),
    );
    widgets::text(
        ui,
        widgets::elide(ui, cfg.endpoint.trim(), theme::ui_font(11.0), width),
        theme::ui_font(11.0),
        theme::text_dim(),
    );
    ui.add_space(4.0);

    let mut prompt = ai.prompt.clone();
    let edit = ui.add_sized(
        vec2(width, 72.0),
        egui::TextEdit::multiline(&mut prompt)
            .hint_text("Ask about the code (Ctrl+Enter)")
            .font(theme::ui_font(13.0)),
    );
    if edit.changed() {
        act(bus, AiAction::SetPrompt(prompt.clone()));
    }
    let send_key =
        edit.has_focus() && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Enter));
    let running = ai.running.is_some();
    // Ask fills the row; the two Explain buttons share the next one, or
    // stack when the tool window is too narrow for both labels.
    ui.add_enabled_ui(!running, |ui| {
        if widgets::button_sized(ui, ButtonKind::Accent, "Ask", Some(width), 30.0).clicked()
            || (send_key && !running)
        {
            act(bus, AiAction::Ask);
        }
        let gap = 6.0;
        let explain = [
            ("Explain Selection", AiAction::ExplainSelection),
            ("Explain Error", AiAction::ExplainError),
        ];
        if width >= 250.0 {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                let half = (width - gap) / 2.0;
                for (label, action) in explain {
                    if widgets::button_sized(ui, ButtonKind::Secondary, label, Some(half), 30.0)
                        .clicked()
                    {
                        act(bus, action);
                    }
                }
            });
        } else {
            for (label, action) in explain {
                if widgets::button_sized(ui, ButtonKind::Secondary, label, Some(width), 30.0)
                    .clicked()
                {
                    act(bus, action);
                }
            }
        }
    });
    if running
        && widgets::button_sized(ui, ButtonKind::Secondary, "Cancel", Some(width), 30.0).clicked()
    {
        act(bus, AiAction::Cancel);
    }
    if widgets::checkbox(
        ui,
        ai.include_context,
        "Send the selection, enclosing symbol and outline of the active file",
    )
    .clicked()
    {
        act(bus, AiAction::ToggleContext);
    }
    widgets::hairline(ui);

    if !ai.question.is_empty() {
        wrapped(ui, &ai.question, 13.0, theme::text_emphasis());
        wrapped(ui, &ai.context, 11.0, theme::text_dim());
    }
    if running {
        let what = if ai.answer.is_empty() {
            "Waiting for the local model…"
        } else {
            "Answering…"
        };
        widgets::text(ui, what, theme::ui_font(12.0), theme::text_secondary());
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(250));
    }
    if let Some(e) = &ai.error {
        wrapped(ui, e, 12.0, theme::error());
    }
    if !ai.answer.is_empty() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.add_enabled_ui(state.active_tab().is_some(), |ui| {
                if widgets::button(ui, ButtonKind::Secondary, "Insert")
                    .on_hover_text("Put the first code block (or the answer) at the caret")
                    .clicked()
                {
                    act(bus, AiAction::Insert);
                }
            });
            if widgets::button(ui, ButtonKind::Secondary, "Copy").clicked() {
                act(bus, AiAction::Copy);
            }
            if widgets::button(ui, ButtonKind::Secondary, "Clear").clicked() {
                act(bus, AiAction::Clear);
            }
            if !ai.model.is_empty() {
                widgets::text(ui, &ai.model, theme::ui_font(11.0), theme::text_dim());
            }
        });
        ScrollArea::vertical()
            .id_salt("ai_answer")
            .auto_shrink([false, false])
            .stick_to_bottom(running)
            .show(ui, |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&ai.answer)
                            .font(theme::mono(12.0))
                            .color(theme::text()),
                    )
                    .wrap()
                    .selectable(true),
                );
            });
    }
}

/// Settings › AI Assistant (local): below the generic settings.
pub fn settings_extra(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    ui.add_space(14.0);
    wrapped(
        ui,
        "Local models only: the address must be this computer (127.0.0.1, ::1 or localhost). \
         The assistant never contacts a cloud service and asks nothing until you click Ask, \
         Explain Selection or Explain Error. Set up a model with Ollama (`ollama pull \
         qwen2.5-coder:7b`) or llama.cpp's llama-server; ai/model-studio in the Daedalus \
         sources shows how to build your own.",
        12.0,
        theme::text_secondary(),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(!state.ai.testing, |ui| {
            if widgets::button(ui, ButtonKind::Secondary, "Test connection").clicked() {
                act(bus, AiAction::TestConnection);
            }
        });
        if state.ai.testing {
            widgets::text(ui, "Asking…", theme::ui_font(12.0), theme::text_secondary());
        }
    });
    match &state.ai.test_result {
        Some(Ok(models)) if models.is_empty() => wrapped(
            ui,
            "Connected, but the server lists no models yet.",
            12.0,
            theme::text(),
        ),
        Some(Ok(models)) => {
            wrapped(
                ui,
                &format!("Connected. Models: {}", models.join(", ")),
                12.0,
                theme::success(),
            );
        }
        Some(Err(e)) => wrapped(ui, e, 12.0, theme::error()),
        None => {}
    }
}
