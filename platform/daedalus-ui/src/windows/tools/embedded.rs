//! Embedded & IoT tool windows: Serial Monitor (bottom), Memory Map and
//! Flash (right). Views only: every change goes out as
//! `Command::Embedded(EmbeddedAction)`; the app opens ports and runs tools.

use daedalus_core::embedded::{self, BAUDS, LineEnding, RegionUse};
use daedalus_core::embedded_state::{EmbeddedAction as A, SerialDir, SerialStatus};
use daedalus_core::{AppState, Command, CommandBus, WindowId};
use egui::{Align, Color32, Layout, RichText, ScrollArea, Sense, Stroke, Ui, vec2};

use crate::theme;
use crate::widgets::{self, ButtonKind};

fn act(bus: &mut CommandBus, a: A) {
    bus.push(Command::Embedded(a));
}

/// Title row with a refresh and a hide button.
fn header(ui: &mut Ui, bus: &mut CommandBus, w: WindowId, refresh: A, tip: &str) {
    ui.horizontal(|ui| {
        ui.add_space(12.0);
        widgets::text(ui, w.title(), theme::semibold(13.0), theme::accent());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add_space(8.0);
            if ui
                .add(egui::Button::new("–").frame(false))
                .on_hover_text("Hide")
                .clicked()
            {
                bus.push(Command::CloseWindow(w));
            }
            if ui
                .add(egui::Button::new("↻").frame(false))
                .on_hover_text(tip)
                .clicked()
            {
                act(bus, refresh);
            }
        });
    });
    widgets::hairline(ui);
}

fn bytes(n: u64) -> String {
    if n >= 1024 * 1024 {
        format!("{:.2} MB", n as f64 / (1024.0 * 1024.0))
    } else if n >= 1024 {
        format!("{:.1} KB", n as f64 / 1024.0)
    } else {
        format!("{n} B")
    }
}

// ---- Serial Monitor --------------------------------------------------------------

pub fn serial_monitor(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let s = &state.embedded.serial;
    ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.add_space(10.0);
        let closed = s.status == SerialStatus::Closed;
        let port_label = if s.port.is_empty() {
            "No port"
        } else {
            s.port.as_str()
        };
        ui.add_enabled_ui(closed, |ui| {
            let opts: Vec<(&str, bool)> =
                s.ports.iter().map(|p| (p.as_str(), *p == s.port)).collect();
            if let Some(i) = widgets::dropdown(ui, "serial_port", port_label, 180.0, &opts) {
                act(bus, A::SelectPort(s.ports[i].clone()));
            }
            if ui
                .add(egui::Button::new("↻"))
                .on_hover_text("Rescan ports")
                .clicked()
            {
                act(bus, A::RefreshPorts);
            }
            let labels: Vec<String> = BAUDS.iter().map(|b| b.to_string()).collect();
            let opts: Vec<(&str, bool)> = labels
                .iter()
                .zip(BAUDS)
                .map(|(l, b)| (l.as_str(), *b == s.baud))
                .collect();
            if let Some(i) = widgets::dropdown(ui, "serial_baud", &s.baud.to_string(), 90.0, &opts)
            {
                act(bus, A::SetBaud(BAUDS[i]));
            }
        });
        match s.status {
            SerialStatus::Closed => {
                if widgets::button(ui, ButtonKind::Accent, "Connect").clicked() {
                    act(bus, A::Connect);
                }
            }
            SerialStatus::Opening => {
                ui.spinner();
            }
            SerialStatus::Open => {
                if widgets::button(ui, ButtonKind::Secondary, "Disconnect").clicked() {
                    act(bus, A::Disconnect);
                }
            }
        }
        ui.separator();
        if widgets::checkbox(ui, s.timestamps, "Timestamps").clicked() {
            act(bus, A::ToggleTimestamps);
        }
        if widgets::checkbox(ui, s.hex, "Hex").clicked() {
            act(bus, A::ToggleHex);
        }
        if widgets::button(ui, ButtonKind::Secondary, "Clear").clicked() {
            act(bus, A::ClearLog);
        }
        if !embedded::SERIAL_SUPPORTED {
            widgets::text(
                ui,
                "Windows: ports are listed, but reading them is not supported yet",
                theme::ui_font(12.0),
                theme::warning(),
            );
        }
    });

    // Send row at the bottom, log above it.
    let send_h = 40.0;
    let log_h = (ui.available_height() - send_h).max(40.0);
    egui::Frame::new()
        .fill(theme::bg_editor())
        .inner_margin(egui::Margin::symmetric(12, 4))
        .show(ui, |ui| {
            ui.set_min_height(log_h - 8.0);
            ui.set_max_height(log_h - 8.0);
            ScrollArea::both()
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show_rows(ui, 17.0, s.log.len(), |ui, range| {
                    for line in s.log.range(range) {
                        let (color, mark) = match line.dir {
                            SerialDir::Rx => (theme::text(), ""),
                            SerialDir::Tx => (theme::accent(), "→ "),
                            SerialDir::Info => (theme::text_dim(), "— "),
                        };
                        let body = if s.hex && line.dir != SerialDir::Info {
                            embedded::hex(&line.bytes)
                        } else {
                            embedded::printable(&line.bytes)
                        };
                        let text = if s.timestamps {
                            format!("{}  {mark}{body}", embedded::clock(line.ms))
                        } else {
                            format!("{mark}{body}")
                        };
                        ui.add(
                            egui::Label::new(
                                RichText::new(text).font(theme::mono(12.0)).color(color),
                            )
                            .extend(),
                        );
                    }
                });
        });
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        let open = s.status == SerialStatus::Open;
        let w = (ui.available_width() - 260.0).max(120.0);
        let (new, resp) = widgets::text_input_sized(
            ui,
            "serial_input",
            &s.input,
            vec2(w, 30.0),
            if open {
                "Line to send (Enter)"
            } else {
                "Connect to send"
            },
            true,
            false,
        );
        if let Some(t) = new {
            act(bus, A::SetInput(t));
        }
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if resp.has_focus()
            && ui.input(|i| i.key_pressed(egui::Key::ArrowUp))
            && let Some(last) = s.sent.last()
        {
            act(bus, A::SetInput(last.clone()));
        }
        let opts: Vec<(&str, bool)> = LineEnding::ALL
            .iter()
            .map(|e| (e.label(), *e == s.ending))
            .collect();
        if let Some(i) = widgets::dropdown(ui, "serial_ending", s.ending.label(), 120.0, &opts) {
            act(bus, A::SetEnding(LineEnding::ALL[i]));
        }
        let clicked = ui
            .add_enabled_ui(open, |ui| widgets::button(ui, ButtonKind::Accent, "Send"))
            .inner
            .clicked();
        if (enter || clicked) && open {
            act(bus, A::Send);
            resp.request_focus();
        }
    });
}

// ---- Memory Map --------------------------------------------------------------------

fn bar(ui: &mut Ui, frac: f32, color: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 10.0), Sense::hover());
    ui.painter().rect_filled(r, 3.0, theme::bg_button());
    let mut fill = r;
    fill.set_width(r.width() * frac.clamp(0.0, 1.0));
    ui.painter().rect_filled(fill, 3.0, color);
    ui.painter().rect_stroke(
        r,
        3.0,
        Stroke::new(1.0, theme::border()),
        egui::StrokeKind::Inside,
    );
}

fn region(ui: &mut Ui, u: &RegionUse, guessed: bool) {
    let frac = if u.region.length == 0 {
        0.0
    } else {
        u.used as f32 / u.region.length as f32
    };
    let color = if frac > 0.9 {
        theme::error()
    } else if frac > 0.75 {
        theme::warning()
    } else {
        theme::accent()
    };
    ui.horizontal(|ui| {
        widgets::text(
            ui,
            &u.region.name,
            theme::semibold(13.0),
            theme::text_emphasis(),
        );
        let size = if guessed {
            format!("{} used (size unknown)", bytes(u.used))
        } else {
            format!(
                "{} / {}  ({:.1} %)",
                bytes(u.used),
                bytes(u.region.length),
                frac * 100.0
            )
        };
        widgets::text(ui, size, theme::mono(12.0), theme::text_secondary());
    });
    widgets::text(
        ui,
        format!("origin 0x{:08X}", u.region.origin),
        theme::mono(11.0),
        theme::text_dim(),
    );
    bar(ui, if guessed { 1.0 } else { frac }, color);
    let biggest = u.sections.iter().map(|s| s.1).max().unwrap_or(1).max(1);
    for (name, size) in &u.sections {
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.allocate_ui(vec2(130.0, 18.0), |ui| {
                widgets::text(ui, name, theme::mono(12.0), theme::text());
            });
            ui.allocate_ui(vec2(80.0, 18.0), |ui| {
                widgets::text(ui, bytes(*size), theme::mono(12.0), theme::text_secondary());
            });
            let (r, _) =
                ui.allocate_exact_size(vec2(ui.available_width().max(20.0), 6.0), Sense::hover());
            let mut f = r;
            f.set_width(r.width() * (*size as f32 / biggest as f32));
            ui.painter().rect_filled(f, 2.0, color.gamma_multiply(0.7));
        });
    }
    ui.add_space(10.0);
}

pub fn memory_map(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let m = &state.embedded.memmap;
    header(
        ui,
        bus,
        WindowId::MemoryMap,
        A::RefreshMemoryMap,
        "Find firmware files",
    );
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let w = ui.available_width();
                widgets::field_label(ui, "Firmware (ELF or linker .map)");
                if let Some(t) =
                    widgets::text_input(ui, "mem_file", &m.file, w, "build/firmware.elf", true)
                {
                    act(bus, A::SetMemoryFile(t));
                }
                if !m.candidates.is_empty() {
                    let names: Vec<String> = m
                        .candidates
                        .iter()
                        .map(|p| {
                            state
                                .project
                                .root
                                .as_deref()
                                .and_then(|r| p.strip_prefix(r).ok())
                                .unwrap_or(p)
                                .display()
                                .to_string()
                        })
                        .collect();
                    let opts: Vec<(&str, bool)> =
                        names.iter().map(|n| (n.as_str(), *n == m.file)).collect();
                    if let Some(i) =
                        widgets::dropdown(ui, "mem_candidates", "Found in the project…", w - 8.0, &opts)
                    {
                        act(bus, A::SetMemoryFile(names[i].clone()));
                    }
                }
                widgets::field_label(ui, "Linker map for region sizes (optional; a .map beside the ELF is used)");
                if let Some(t) = widgets::text_input(ui, "mem_map", &m.map, w, "build/firmware.map", true) {
                    act(bus, A::SetMapFile(t));
                }
                ui.horizontal(|ui| {
                    if widgets::button(ui, ButtonKind::Accent, "Analyze").clicked() {
                        act(bus, A::LoadMemoryMap);
                    }
                    if m.loading {
                        ui.spinner();
                    }
                });
                ui.add_space(8.0);
                match &m.report {
                    None => {
                        widgets::text(
                            ui,
                            "Pick a firmware image to see FLASH and RAM use per section. Uses objdump -h or size -A from your toolchain.",
                            theme::ui_font(12.0),
                            theme::text_dim(),
                        );
                    }
                    Some(Err(e)) => {
                        widgets::text(ui, e, theme::ui_font(12.0), theme::error());
                    }
                    Some(Ok(r)) => {
                        if r.guessed {
                            widgets::text(
                                ui,
                                "No linker map: regions guessed from section addresses (sizes unknown).",
                                theme::ui_font(12.0),
                                theme::warning(),
                            );
                        }
                        for u in &r.regions {
                            region(ui, u, r.guessed);
                        }
                        widgets::hairline(ui);
                        widgets::text(ui, "Sections", theme::semibold(12.0), theme::text_secondary());
                        egui::Grid::new("mem_sections").striped(true).show(ui, |ui| {
                            for h in ["Name", "Size", "Address", "Load"] {
                                ui.label(RichText::new(h).color(theme::text_dim()));
                            }
                            ui.end_row();
                            for s in &r.sections {
                                ui.monospace(&s.name);
                                ui.monospace(bytes(s.size));
                                ui.monospace(format!("0x{:08X}", s.addr));
                                ui.monospace(format!("0x{:08X}", s.lma));
                                ui.end_row();
                            }
                        });
                    }
                }
            });
    });
}

// ---- Flash ------------------------------------------------------------------------

pub fn flash(ui: &mut Ui, state: &AppState, bus: &mut CommandBus) {
    let f = &state.embedded.flash;
    header(
        ui,
        bus,
        WindowId::Flash,
        A::RefreshFlash,
        "Detect tools, ports and firmware",
    );
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(14, 10))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                let w = ui.available_width();
                let board = &embedded::BOARDS[f.spec.board.min(embedded::BOARDS.len() - 1)];
                widgets::field_label(ui, "Board");
                let opts: Vec<(&str, bool)> = embedded::BOARDS
                    .iter()
                    .enumerate()
                    .map(|(i, b)| (b.name, i == f.spec.board))
                    .collect();
                if let Some(i) = widgets::dropdown(ui, "flash_board", board.name, w - 8.0, &opts) {
                    act(bus, A::SetBoard(i));
                }
                let method = &board.methods[f.spec.method.min(board.methods.len() - 1)];
                widgets::field_label(ui, "Method");
                let installed = |p: &str| f.tools.iter().any(|(t, ok)| *t == p && *ok);
                let labels: Vec<String> = board
                    .methods
                    .iter()
                    .map(|m| {
                        let mark = if installed(m.program) { "" } else { "  (not installed)" };
                        format!("{}{mark}", m.label)
                    })
                    .collect();
                let opts: Vec<(&str, bool)> = labels
                    .iter()
                    .enumerate()
                    .map(|(i, l)| (l.as_str(), i == f.spec.method))
                    .collect();
                if let Some(i) = widgets::dropdown(ui, "flash_method", method.label, w - 8.0, &opts) {
                    act(bus, A::SetMethod(i));
                }
                if method.needs_port {
                    widgets::field_label(ui, "Port");
                    let ports = &state.embedded.serial.ports;
                    let label = if f.spec.port.is_empty() { "No port" } else { f.spec.port.as_str() };
                    let opts: Vec<(&str, bool)> =
                        ports.iter().map(|p| (p.as_str(), *p == f.spec.port)).collect();
                    if let Some(i) = widgets::dropdown(ui, "flash_port", label, w - 8.0, &opts) {
                        act(bus, A::SetFlashPort(ports[i].clone()));
                    }
                }
                if !method.artifacts.is_empty() {
                    widgets::field_label(ui, &format!("Firmware ({})", method.artifacts.join(", ")));
                    if let Some(t) =
                        widgets::text_input(ui, "flash_file", &f.spec.artifact, w, "build/firmware.bin", true)
                    {
                        act(bus, A::SetArtifact(t));
                    }
                    if !f.artifacts.is_empty() {
                        let names: Vec<String> = f
                            .artifacts
                            .iter()
                            .map(|p| {
                                state
                                    .project
                                    .root
                                    .as_deref()
                                    .and_then(|r| p.strip_prefix(r).ok())
                                    .unwrap_or(p)
                                    .display()
                                    .to_string()
                            })
                            .collect();
                        let opts: Vec<(&str, bool)> =
                            names.iter().map(|n| (n.as_str(), *n == f.spec.artifact)).collect();
                        if let Some(i) =
                            widgets::dropdown(ui, "flash_found", "Found in the project…", w - 8.0, &opts)
                        {
                            act(bus, A::SetArtifact(names[i].clone()));
                        }
                    }
                } else {
                    widgets::text(
                        ui,
                        "Builds and flashes the open project folder.",
                        theme::ui_font(12.0),
                        theme::text_dim(),
                    );
                }
                if !board.target_label.is_empty() {
                    widgets::field_label(ui, board.target_label);
                    if let Some(t) =
                        widgets::text_input(ui, "flash_target", &f.spec.target, w, board.default_target, true)
                    {
                        act(bus, A::SetTarget(t));
                    }
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let ok = installed(method.program);
                    let resp = ui
                        .add_enabled_ui(ok && state.run.status != daedalus_core::state::RunStatus::Running, |ui| {
                            widgets::button(ui, ButtonKind::Accent, "Flash")
                        })
                        .inner;
                    if resp.clicked() {
                        act(bus, A::Flash);
                    }
                    if !ok {
                        widgets::text(
                            ui,
                            format!("{} is not on PATH", method.program),
                            theme::ui_font(12.0),
                            theme::warning(),
                        );
                    }
                });
                widgets::text(
                    ui,
                    "Output streams to the Run console. Nothing is flashed until you click Flash.",
                    theme::ui_font(11.0),
                    theme::text_dim(),
                );
                ui.add_space(8.0);
                widgets::hairline(ui);
                widgets::text(ui, "Tools", theme::semibold(12.0), theme::text_secondary());
                for (t, ok) in &f.tools {
                    ui.horizontal(|ui| {
                        let (c, mark) = if *ok {
                            (theme::success(), "●")
                        } else {
                            (theme::text_dim(), "○")
                        };
                        widgets::text(ui, mark, theme::ui_font(12.0), c);
                        widgets::text(ui, *t, theme::mono(12.0), theme::text());
                    });
                }
            });
    });
}
