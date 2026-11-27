//! Wires the command bus, keymap and effects to eframe.

use std::time::{Duration, Instant};

use daedalus_core::{AppState, Command, CommandBus};
use egui::{KeyboardShortcut, ViewportCommand};

use crate::shift_shift::ShiftShift;
use crate::sysinfo;

pub struct DaedalusApp {
    state: AppState,
    bus: CommandBus,
    keymap: Vec<(KeyboardShortcut, Command)>,
    shift_shift: ShiftShift,
    last_poll: Option<Instant>,
    /// `DAEDALUS_WINDOW_SIZE=WxH`: force a window size after startup (layout
    /// checks at 1440×900 / 1280 px when the window manager auto-maximises).
    forced_size: Option<(egui::Vec2, u32)>,
    /// Set once the user confirmed exit, so the close request goes through.
    allow_close: bool,
}

impl DaedalusApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        daedalus_ui::theme::install(&cc.egui_ctx);
        // `DAEDALUS_PPP=1`: pin pixels-per-point (layout checks on scaled displays).
        if let Some(ppp) = std::env::var("DAEDALUS_PPP")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
        {
            let native = cc.egui_ctx.native_pixels_per_point().unwrap_or(1.0);
            cc.egui_ctx.set_zoom_factor(ppp / native);
        }
        Self {
            // placeholder: the artboard sample project is shown when no path is given, until the Welcome screen (milestone 6)
            state: AppState::placeholder(),
            bus: CommandBus::new(),
            keymap: daedalus_ui::actions::keymap(),
            shift_shift: ShiftShift::default(),
            last_poll: None,
            forced_size: forced_size_from_env().map(|s| (s, 0)),
            allow_close: false,
        }
        .with_startup_path()
    }

    /// `daedalus <dir>` opens a project; `daedalus <file>` opens its folder and the file.
    fn with_startup_path(mut self) -> Self {
        let Some(arg) = std::env::args_os().nth(1) else {
            return self;
        };
        let path = std::path::PathBuf::from(arg);
        let path = path.canonicalize().unwrap_or(path);
        if path.is_file() {
            let root = daedalus_core::project::find_root(&path);
            self.bus.push(Command::OpenProject(root));
            self.bus.push(Command::OpenFile(path));
        } else {
            self.bus.push(Command::OpenProject(path));
        }
        self
    }

    fn apply_forced_size(&mut self, ctx: &egui::Context) {
        let Some((size, frames)) = &mut self.forced_size else {
            return;
        };
        *frames += 1;
        // Give the window manager a few frames to finish mapping the window.
        if *frames == 3 {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
        } else if *frames == 6 {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(*size));
            self.forced_size = None;
        }
        ctx.request_repaint();
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let (shift, other) = ctx.input(|i| {
            let m = i.modifiers;
            let other = m.ctrl || m.alt || m.command || m.mac_cmd || !i.keys_down.is_empty();
            (m.shift, other)
        });
        if self.shift_shift.update(shift, other, now) {
            self.bus.push(Command::ShowWindow(
                daedalus_core::WindowId::SearchEverywhere,
            ));
        }

        let keymap = &self.keymap;
        let bus = &mut self.bus;
        ctx.input_mut(|i| {
            for (shortcut, cmd) in keymap {
                if i.consume_shortcut(shortcut) {
                    bus.push(cmd.clone());
                }
            }
        });
        if (self.state.search_open || self.state.dialog.is_some())
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.bus.push(Command::HideActiveToolWindows);
        }
    }

    fn poll_system(&mut self) {
        if self
            .last_poll
            .is_some_and(|t| t.elapsed() < Duration::from_secs(2))
        {
            return;
        }
        self.last_poll = Some(Instant::now());
        let (used, total) = sysinfo::memory_mb();
        self.state.status.memory_used_mb = used;
        self.state.status.memory_total_mb = total;
    }

    fn process_commands(&mut self, ctx: &egui::Context) {
        let mut any = false;
        // Effects may enqueue follow-up commands; bound the loop defensively.
        for _ in 0..8 {
            if self.bus.is_empty() {
                break;
            }
            any = true;
            let cmds: Vec<Command> = self.bus.drain().collect();
            for cmd in cmds {
                if let Some(effect) = self.state.apply(cmd) {
                    self.effect(ctx, effect);
                }
            }
        }
        if let Some(text) = self.state.clipboard_out.take() {
            ctx.copy_text(text);
        }
        if any {
            ctx.request_repaint();
        }
    }

    /// Commands that need the outside world.
    fn effect(&mut self, ctx: &egui::Context, cmd: Command) {
        match cmd {
            Command::ForceQuit => {
                self.allow_close = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
            Command::PasteFromClipboard => ctx.send_viewport_cmd(ViewportCommand::RequestPaste),
            Command::Run | Command::Stop => {
                // placeholder: cargo/Gradle runner wired in milestone 4
                self.state.report("Runner arrives in milestone 4", false);
            }
            Command::Debug => {
                // placeholder: DAP debugger wired in milestone 8
                self.state.report("Debugger arrives in milestone 8", false);
            }
            other => {
                // Every remaining command is handled by AppState::apply.
                debug_assert!(false, "unhandled command {other:?}");
            }
        }
    }

    /// The window's close button goes through the same unsaved-changes prompt.
    fn intercept_close(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_close
            && self.state.has_unsaved()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.bus.push(Command::Quit);
        }
    }
}

impl eframe::App for DaedalusApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.apply_forced_size(&ctx);
        self.intercept_close(&ctx);
        self.poll_system();
        self.handle_input(&ctx);
        daedalus_ui::show(ui, &self.state, &mut self.bus);
        self.process_commands(&ctx);
        // Keep the memory readout fresh without spinning.
        ctx.request_repaint_after(Duration::from_secs(2));
    }
}

fn forced_size_from_env() -> Option<egui::Vec2> {
    let v = std::env::var("DAEDALUS_WINDOW_SIZE").ok()?;
    let (w, h) = v.split_once('x')?;
    Some(egui::vec2(w.trim().parse().ok()?, h.trim().parse().ok()?))
}
