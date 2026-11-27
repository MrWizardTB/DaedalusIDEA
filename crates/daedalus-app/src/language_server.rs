//! The language-server process (rust-analyzer) and document sync.
//!
//! Protocol logic lives in [`daedalus_core::lsp::LspClient`]; this module
//! moves bytes and mirrors the open editors into the server by diffing
//! `AppState` each frame (open / change / save / close).

use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command as Process, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use daedalus_core::lsp::{self, Decoder, LspClient, LspEvent, ServerState};
use daedalus_core::{AppState, Command, Language};
use serde_json::Value;

/// Typing pauses this long before the server sees the new text.
const CHANGE_DEBOUNCE: Duration = Duration::from_millis(200);

pub struct LanguageServer {
    name: String,
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<Value>,
    client: LspClient,
    stderr_tail: Arc<Mutex<VecDeque<String>>>,
    /// Buffer version and when it was first seen unsent.
    dirty_since: HashMap<PathBuf, (u64, Instant)>,
    /// Buffer version for which didSave was last sent.
    saved: HashMap<PathBuf, u64>,
}

impl LanguageServer {
    pub fn start(
        language: Language,
        root: PathBuf,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        let exe = lsp::find_server(language).ok_or_else(|| {
            "rust-analyzer not found; install it with `rustup component add rust-analyzer`"
                .to_owned()
        })?;
        let name = exe
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "language server".into());
        let mut child = Process::new(&exe)
            .current_dir(&root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Cannot start {}: {e}", exe.display()))?;
        let stdin = child.stdin.take().ok_or("no stdin")?;
        let stdout = child.stdout.take().ok_or("no stdout")?;
        let stderr = child.stderr.take().ok_or("no stderr")?;

        let (tx, rx) = std::sync::mpsc::channel();
        let repaint = Arc::new(repaint);
        let wake = repaint.clone();
        std::thread::Builder::new()
            .name("daedalus-lsp-read".into())
            .spawn(move || {
                let mut stdout = stdout;
                let mut decoder = Decoder::default();
                let mut buf = [0u8; 32 * 1024];
                loop {
                    match stdout.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            decoder.push(&buf[..n]);
                            let mut any = false;
                            while let Some(msg) = decoder.next_message() {
                                if let Ok(v) = msg
                                    && tx.send(v).is_err()
                                {
                                    return;
                                }
                                any = true;
                            }
                            if any {
                                wake();
                            }
                        }
                    }
                }
                wake();
            })
            .map_err(|e| e.to_string())?;

        let stderr_tail = Arc::new(Mutex::new(VecDeque::new()));
        let tail = stderr_tail.clone();
        let _ = std::thread::Builder::new()
            .name("daedalus-lsp-stderr".into())
            .spawn(move || {
                for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                    if let Ok(mut t) = tail.lock() {
                        if t.len() >= 20 {
                            t.pop_front();
                        }
                        t.push_back(line);
                    }
                }
            });

        let mut server = Self {
            name,
            child,
            stdin,
            rx,
            client: LspClient::new(language, &root),
            stderr_tail,
            dirty_since: HashMap::new(),
            saved: HashMap::new(),
        };
        let init = server.client.initialize(std::process::id());
        server.send(&init);
        Ok(server)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    fn send(&mut self, msg: &Value) {
        let _ = self
            .stdin
            .write_all(&lsp::encode(msg))
            .and_then(|_| self.stdin.flush());
    }

    /// Handle incoming messages. Returns false once the server is gone.
    pub fn poll(&mut self, out: &mut Vec<Command>) -> bool {
        loop {
            match self.rx.try_recv() {
                Ok(msg) => {
                    for ev in self.client.handle(msg) {
                        match ev {
                            LspEvent::Send(m) => self.send(&m),
                            LspEvent::Ready => {
                                out.push(Command::LspStatus(format!("{}: ready", self.name)))
                            }
                            LspEvent::Diagnostics { path, items } => {
                                out.push(Command::Diagnostics { path, items })
                            }
                            LspEvent::Status(s) => out.push(Command::LspStatus(if s.is_empty() {
                                format!("{}: ready", self.name)
                            } else {
                                format!("{}: {s}", self.name)
                            })),
                            LspEvent::Error(e) => {
                                out.push(Command::LspStatus(format!("{}: {e}", self.name)))
                            }
                        }
                    }
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    if self.client.state != ServerState::ShuttingDown {
                        let last = self
                            .stderr_tail
                            .lock()
                            .ok()
                            .and_then(|t| t.back().cloned())
                            .unwrap_or_default();
                        out.push(Command::LspStatus(format!(
                            "{} exited {}",
                            self.name,
                            if last.is_empty() {
                                String::new()
                            } else {
                                format!("({last})")
                            }
                        )));
                    }
                    return false;
                }
            }
        }
    }

    /// Mirror open editors into the server. Returns true if a change is
    /// waiting on the debounce (the caller should repaint soon).
    pub fn sync(&mut self, state: &AppState) -> bool {
        if self.client.state != ServerState::Ready {
            return false;
        }
        let root = self.client.root.clone();
        let lang = self.client.language;
        let mut waiting = false;
        let mut live = Vec::new();
        for tab in &state.editors {
            let Some(path) = &tab.path else { continue };
            if tab.language != lang || !path.starts_with(&root) {
                continue;
            }
            live.push(path.clone());
            let version = tab.buffer.version();
            if !self.client.is_open(path) {
                let msg = self
                    .client
                    .did_open(path, &tab.buffer.rope().to_string(), version);
                self.send(&msg);
                self.saved.insert(path.clone(), version);
                continue;
            }
            if self.client.synced_version(path) != Some(version) {
                let since = self
                    .dirty_since
                    .entry(path.clone())
                    .or_insert((version, Instant::now()));
                if since.0 != version {
                    *since = (version, Instant::now());
                }
                // Saves flush immediately; typing waits for a pause.
                if !tab.buffer.is_dirty() || since.1.elapsed() >= CHANGE_DEBOUNCE {
                    if let Some(msg) =
                        self.client
                            .did_change(path, &tab.buffer.rope().to_string(), version)
                    {
                        self.send(&msg);
                    }
                    self.dirty_since.remove(path);
                } else {
                    waiting = true;
                }
            }
            // Saved (clean) at a version we have not announced: didSave.
            if !tab.buffer.is_dirty()
                && self.client.synced_version(path) == Some(version)
                && self.saved.get(path) != Some(&version)
            {
                if let Some(msg) = self.client.did_save(path) {
                    self.send(&msg);
                }
                self.saved.insert(path.clone(), version);
            }
        }
        for path in self.client.open_paths() {
            if !live.contains(&path) {
                if let Some(msg) = self.client.did_close(&path) {
                    self.send(&msg);
                }
                self.saved.remove(&path);
                self.dirty_since.remove(&path);
            }
        }
        waiting
    }

    pub fn shutdown(mut self) {
        for msg in self.client.shutdown() {
            self.send(&msg);
        }
        // Give it a moment to exit cleanly, then make sure.
        let deadline = Instant::now() + Duration::from_millis(300);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = self.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use daedalus_core::lsp::Severity;
    use daedalus_core::state::EditorTab;

    /// End-to-end with the real rust-analyzer (slow: loads the sysroot and
    /// runs `cargo check`). `cargo test -p daedalus-app -- --ignored`
    #[test]
    #[ignore]
    fn rust_analyzer_publishes_diagnostics_for_an_open_file() {
        if lsp::find_server(Language::Rust).is_none() {
            eprintln!("rust-analyzer not installed; skipping");
            return;
        }
        let root = std::env::temp_dir().join(format!("daedalus-ra-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"ra_probe\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        let main = root.join("src/main.rs");
        std::fs::write(&main, "fn main() {\n    let x: i32 = \"text\";\n}\n").unwrap();
        let root = root.canonicalize().unwrap();
        let main = main.canonicalize().unwrap();

        let mut state = AppState::default();
        state.project.root = Some(root.clone());
        state.open_tab(EditorTab::open(&main).unwrap());

        let mut server = LanguageServer::start(Language::Rust, root.clone(), || {}).unwrap();
        let deadline = Instant::now() + Duration::from_secs(180);
        let mut found = None;
        while Instant::now() < deadline && found.is_none() {
            let mut out = Vec::new();
            assert!(server.poll(&mut out), "server exited: {out:?}");
            server.sync(&state);
            for c in out {
                if let Command::Diagnostics { path, items } = c
                    && path == main
                    && let Some(d) = items.iter().find(|d| d.severity == Severity::Error)
                {
                    found = Some(d.clone());
                }
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        server.shutdown();
        let _ = std::fs::remove_dir_all(&root);
        let d = found.expect("no error diagnostic from rust-analyzer within 180 s");
        assert_eq!(d.line, 1, "{d:?}");
        eprintln!("rust-analyzer: {:?} {}", d.code, d.message);
    }
}
