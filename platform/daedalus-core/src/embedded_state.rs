//! State behind the Embedded & IoT tool windows: Serial Monitor, Memory
//! Map and Flash. Ports are opened, read and written by the app shell on a
//! reader thread (effects `SerialOpen` / `SerialWrite` / `SerialClose`);
//! flashing goes through the Run pipeline, so its output streams into the
//! Run console. Nothing starts without a click.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use crate::command::Command;
use crate::embedded::{self, FlashSpec, LineEnding, LineSplitter, MemReport};
use crate::state::AppState;

/// Lines the Serial Monitor keeps (older ones scroll away).
pub const SERIAL_LOG_LINES: usize = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SerialDir {
    /// From the device.
    Rx,
    /// Sent by the user.
    Tx,
    /// Connected, disconnected, errors.
    Info,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SerialLine {
    /// Milliseconds since the Unix epoch.
    pub ms: u128,
    pub dir: SerialDir,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SerialStatus {
    #[default]
    Closed,
    Opening,
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SerialUi {
    pub ports: Vec<String>,
    pub port: String,
    pub baud: u32,
    pub status: SerialStatus,
    pub log: VecDeque<SerialLine>,
    pub splitter: LineSplitter,
    pub input: String,
    pub hex: bool,
    pub timestamps: bool,
    pub ending: LineEnding,
    /// Lines sent, newest last (Up/Down in the input).
    pub sent: Vec<String>,
}

impl Default for SerialUi {
    fn default() -> Self {
        Self {
            ports: Vec::new(),
            port: String::new(),
            baud: 115_200,
            status: SerialStatus::Closed,
            log: VecDeque::new(),
            splitter: LineSplitter::default(),
            input: String::new(),
            hex: false,
            timestamps: true,
            ending: LineEnding::Lf,
            sent: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemoryMapUi {
    /// ELF and `.map` files under the project's build folders.
    pub candidates: Vec<PathBuf>,
    /// ELF or `.map` the user picked (or typed).
    pub file: String,
    /// Optional linker map for the regions.
    pub map: String,
    pub loading: bool,
    pub report: Option<Result<MemReport, String>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FlashUi {
    pub spec: FlashSpec,
    /// Each flashing program and whether it is on PATH.
    pub tools: Vec<(&'static str, bool)>,
    /// Firmware files found in the project for the chosen method.
    pub artifacts: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EmbeddedUi {
    pub serial: SerialUi,
    pub memmap: MemoryMapUi,
    pub flash: FlashUi,
}

/// Serial Monitor, Memory Map and Flash actions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EmbeddedAction {
    RefreshPorts,
    SelectPort(String),
    SetBaud(u32),
    Connect,
    Disconnect,
    SetInput(String),
    /// Send the input line with the chosen line ending.
    Send,
    ToggleHex,
    ToggleTimestamps,
    SetEnding(LineEnding),
    ClearLog,
    /// Re-scan the project for ELF / map files.
    RefreshMemoryMap,
    SetMemoryFile(String),
    SetMapFile(String),
    LoadMemoryMap,
    /// Re-detect flashing tools, ports and firmware files.
    RefreshFlash,
    SetBoard(usize),
    SetMethod(usize),
    SetFlashPort(String),
    SetArtifact(String),
    SetTarget(String),
    /// Run the flasher (Run console).
    Flash,
}

fn now_ms() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

impl SerialUi {
    pub fn push(&mut self, dir: SerialDir, bytes: Vec<u8>) {
        self.log.push_back(SerialLine {
            ms: now_ms(),
            dir,
            bytes,
        });
        while self.log.len() > SERIAL_LOG_LINES {
            self.log.pop_front();
        }
    }

    fn info(&mut self, text: impl Into<String>) {
        self.push(SerialDir::Info, text.into().into_bytes());
    }
}

/// `p` relative to `root` when inside it.
fn shown(root: Option<&Path>, p: &Path) -> String {
    root.and_then(|r| p.strip_prefix(r).ok())
        .unwrap_or(p)
        .display()
        .to_string()
}

impl AppState {
    /// Absolute path for a file the user typed (relative to the project).
    fn embedded_path(&self, typed: &str) -> PathBuf {
        let p = PathBuf::from(typed.trim());
        match &self.project.root {
            Some(r) if p.is_relative() => r.join(p),
            _ => p,
        }
    }

    pub(crate) fn refresh_serial_ports(&mut self) {
        let s = &mut self.embedded.serial;
        s.ports = embedded::list_ports();
        if s.port.is_empty()
            && let Some(p) = s.ports.first()
        {
            s.port = p.clone();
        }
        let f = &mut self.embedded.flash;
        if f.spec.port.is_empty() {
            f.spec.port = self.embedded.serial.port.clone();
        }
    }

    pub(crate) fn refresh_memory_map(&mut self) {
        let m = &mut self.embedded.memmap;
        m.candidates = match &self.project.root {
            Some(r) => embedded::find_artifacts(r, &["elf", "map", "axf", "out"]),
            None => Vec::new(),
        };
        if m.file.is_empty()
            && let Some(p) = m.candidates.first()
        {
            m.file = shown(self.project.root.as_deref(), p);
        }
    }

    pub(crate) fn refresh_flash(&mut self) {
        self.refresh_serial_ports();
        let f = &mut self.embedded.flash;
        f.tools = embedded::detect_tools();
        let exts = embedded::BOARDS
            .get(f.spec.board)
            .and_then(|b| b.methods.get(f.spec.method))
            .map(|m| m.artifacts)
            .unwrap_or(&[]);
        f.artifacts = match (&self.project.root, exts.is_empty()) {
            (Some(r), false) => embedded::find_artifacts(r, exts),
            _ => Vec::new(),
        };
        if f.spec.artifact.is_empty()
            && let Some(p) = f.artifacts.first()
        {
            f.spec.artifact = shown(self.project.root.as_deref(), p);
        }
    }

    pub(crate) fn embedded_action(&mut self, action: EmbeddedAction) {
        use EmbeddedAction as A;
        match action {
            A::RefreshPorts => self.refresh_serial_ports(),
            A::SelectPort(p) => self.embedded.serial.port = p,
            A::SetBaud(b) => self.embedded.serial.baud = b,
            A::Connect => {
                let s = &mut self.embedded.serial;
                if s.status != SerialStatus::Closed {
                    return;
                }
                if s.port.trim().is_empty() {
                    self.report("Pick a serial port first", true);
                    return;
                }
                s.status = SerialStatus::Opening;
                let (port, baud) = (s.port.trim().to_owned(), s.baud);
                s.info(format!("Connecting to {port} at {baud} baud…"));
                self.effects.push(Command::SerialOpen { port, baud });
            }
            A::Disconnect => {
                if self.embedded.serial.status != SerialStatus::Closed {
                    self.effects.push(Command::SerialClose);
                }
            }
            A::SetInput(t) => self.embedded.serial.input = t,
            A::Send => {
                let s = &mut self.embedded.serial;
                if s.status != SerialStatus::Open {
                    self.report("Connect to a port first", true);
                    return;
                }
                let line = std::mem::take(&mut s.input);
                let mut bytes = line.clone().into_bytes();
                bytes.extend_from_slice(s.ending.bytes());
                if bytes.is_empty() {
                    return;
                }
                if !line.is_empty() && s.sent.last() != Some(&line) {
                    s.sent.push(line.clone());
                }
                s.push(SerialDir::Tx, line.into_bytes());
                self.effects.push(Command::SerialWrite(bytes));
            }
            A::ToggleHex => self.embedded.serial.hex ^= true,
            A::ToggleTimestamps => self.embedded.serial.timestamps ^= true,
            A::SetEnding(e) => self.embedded.serial.ending = e,
            A::ClearLog => {
                self.embedded.serial.log.clear();
                self.embedded.serial.splitter.take_pending();
            }
            A::RefreshMemoryMap => self.refresh_memory_map(),
            A::SetMemoryFile(f) => self.embedded.memmap.file = f,
            A::SetMapFile(f) => self.embedded.memmap.map = f,
            A::LoadMemoryMap => {
                let m = &self.embedded.memmap;
                if m.loading {
                    return;
                }
                if m.file.trim().is_empty() {
                    self.report("Pick an ELF or .map file", true);
                    return;
                }
                let file = self.embedded_path(&m.file);
                let map = (!m.map.trim().is_empty()).then(|| self.embedded_path(&m.map));
                self.embedded.memmap.loading = true;
                self.effects.push(Command::LoadMemoryMap { file, map });
            }
            A::RefreshFlash => self.refresh_flash(),
            A::SetBoard(b) => {
                let f = &mut self.embedded.flash;
                if f.spec.board != b {
                    f.spec.board = b;
                    f.spec.method = 0;
                    f.spec.target.clear();
                    f.spec.artifact.clear();
                    self.refresh_flash();
                }
            }
            A::SetMethod(m) => {
                if self.embedded.flash.spec.method != m {
                    self.embedded.flash.spec.method = m;
                    self.embedded.flash.spec.artifact.clear();
                    self.refresh_flash();
                }
            }
            A::SetFlashPort(p) => self.embedded.flash.spec.port = p,
            A::SetArtifact(a) => self.embedded.flash.spec.artifact = a,
            A::SetTarget(t) => self.embedded.flash.spec.target = t,
            A::Flash => self.flash(),
        }
    }

    fn flash(&mut self) {
        let mut spec = self.embedded.flash.spec.clone();
        if !spec.artifact.trim().is_empty() {
            let p = self.embedded_path(&spec.artifact);
            if !p.is_file() {
                self.report(format!("{} does not exist; build first", p.display()), true);
                return;
            }
            spec.artifact = p.display().to_string();
        }
        let (program, args) = match embedded::flash_command(&spec) {
            Ok(c) => c,
            Err(e) => {
                self.report(e, true);
                return;
            }
        };
        let Some(path) = crate::lsp::which(&program) else {
            self.report(
                format!("{program} is not installed (not on PATH); see Help › Doctor"),
                true,
            );
            return;
        };
        let cwd = self
            .project
            .root
            .clone()
            .or_else(|| {
                PathBuf::from(&spec.artifact)
                    .parent()
                    .map(Path::to_path_buf)
            })
            .unwrap_or_else(std::env::temp_dir);
        // The flasher needs the port: let go of it first.
        if self.embedded.serial.status != SerialStatus::Closed
            && self.embedded.serial.port.trim() == spec.port.trim()
        {
            self.effects.push(Command::SerialClose);
        }
        let launch = crate::run::Launch {
            name: format!("Flash ({program})"),
            program: path,
            args,
            cwd,
            env: Vec::new(),
            input: crate::run::RunInput::Pipes,
        };
        self.launch_adhoc(&launch.name.clone(), launch, true);
    }

    pub(crate) fn serial_opened(&mut self, result: Result<String, String>) {
        let s = &mut self.embedded.serial;
        match result {
            Ok(port) => {
                s.status = SerialStatus::Open;
                s.info(format!("Connected to {port}"));
            }
            Err(e) => {
                s.status = SerialStatus::Closed;
                s.info(format!("Cannot open: {e}"));
                self.report(e, true);
            }
        }
    }

    pub(crate) fn serial_data(&mut self, data: Vec<u8>) {
        let s = &mut self.embedded.serial;
        for line in s.splitter.push(&data) {
            s.push(SerialDir::Rx, line);
        }
    }

    pub(crate) fn serial_closed(&mut self, error: Option<String>) {
        let s = &mut self.embedded.serial;
        let tail = s.splitter.take_pending();
        if !tail.is_empty() {
            s.push(SerialDir::Rx, tail);
        }
        s.status = SerialStatus::Closed;
        match error {
            Some(e) => s.info(format!("Disconnected: {e}")),
            None => s.info("Disconnected"),
        }
    }

    pub(crate) fn memory_map_loaded(&mut self, report: Result<MemReport, String>) {
        self.embedded.memmap.loading = false;
        self.embedded.memmap.report = Some(report);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::WindowId;

    fn state() -> AppState {
        AppState::default()
    }

    #[test]
    fn connect_send_receive_disconnect() {
        let mut s = state();
        let fx = s.apply(Command::Embedded(EmbeddedAction::Connect));
        assert!(fx.is_empty(), "no port: nothing opened");
        s.apply(Command::Embedded(EmbeddedAction::SelectPort(
            "/dev/ttyUSB9".into(),
        )));
        s.apply(Command::Embedded(EmbeddedAction::SetBaud(9600)));
        let fx = s.apply(Command::Embedded(EmbeddedAction::Connect));
        assert_eq!(
            fx,
            [Command::SerialOpen {
                port: "/dev/ttyUSB9".into(),
                baud: 9600
            }]
        );
        assert_eq!(s.embedded.serial.status, SerialStatus::Opening);
        s.apply(Command::SerialOpened(Ok("/dev/ttyUSB9".into())));
        assert_eq!(s.embedded.serial.status, SerialStatus::Open);
        s.apply(Command::Embedded(EmbeddedAction::SetEnding(
            LineEnding::CrLf,
        )));
        s.apply(Command::Embedded(EmbeddedAction::SetInput("AT".into())));
        let fx = s.apply(Command::Embedded(EmbeddedAction::Send));
        assert_eq!(fx, [Command::SerialWrite(b"AT\r\n".to_vec())]);
        assert_eq!(s.embedded.serial.sent, ["AT"]);
        s.apply(Command::SerialData(b"OK\r\nte".to_vec()));
        s.apply(Command::SerialData(b"mp=21\n".to_vec()));
        let rx: Vec<_> = s
            .embedded
            .serial
            .log
            .iter()
            .filter(|l| l.dir == SerialDir::Rx)
            .map(|l| l.bytes.clone())
            .collect();
        assert_eq!(rx, [b"OK".to_vec(), b"temp=21".to_vec()]);
        let fx = s.apply(Command::Embedded(EmbeddedAction::Disconnect));
        assert_eq!(fx, [Command::SerialClose]);
        s.apply(Command::SerialClosed(None));
        assert_eq!(s.embedded.serial.status, SerialStatus::Closed);
        let fx = s.apply(Command::Embedded(EmbeddedAction::Send));
        assert!(fx.is_empty(), "closed: nothing written");
    }

    #[test]
    fn log_is_bounded_and_open_errors_close() {
        let mut s = state();
        for i in 0..SERIAL_LOG_LINES + 10 {
            s.apply(Command::SerialData(format!("{i}\n").into_bytes()));
        }
        assert_eq!(s.embedded.serial.log.len(), SERIAL_LOG_LINES);
        s.embedded.serial.status = SerialStatus::Opening;
        s.apply(Command::SerialOpened(Err("busy".into())));
        assert_eq!(s.embedded.serial.status, SerialStatus::Closed);
    }

    #[test]
    fn memory_map_and_flash_need_a_file() {
        let mut s = state();
        let fx = s.apply(Command::Embedded(EmbeddedAction::LoadMemoryMap));
        assert!(fx.is_empty());
        s.apply(Command::Embedded(EmbeddedAction::SetMemoryFile(
            "/tmp/fw.elf".into(),
        )));
        let fx = s.apply(Command::Embedded(EmbeddedAction::LoadMemoryMap));
        assert_eq!(
            fx,
            [Command::LoadMemoryMap {
                file: "/tmp/fw.elf".into(),
                map: None
            }]
        );
        s.apply(Command::MemoryMapLoaded(Box::new(Err("x".into()))));
        assert!(!s.embedded.memmap.loading);
        // Flashing a file that does not exist runs nothing.
        s.apply(Command::Embedded(EmbeddedAction::SetBoard(3)));
        s.apply(Command::Embedded(EmbeddedAction::SetArtifact(
            "/nonexistent/fw.uf2".into(),
        )));
        let fx = s.apply(Command::Embedded(EmbeddedAction::Flash));
        assert!(!fx.iter().any(|c| matches!(c, Command::StartRun(_))));
        assert!(s.status.error);
        let _ = WindowId::Flash;
    }
}
