//! A language server under supervision: the existing [`LanguageServer`]
//! launch path wrapped with [`daedalus_core::supervisor`]. A crash, a
//! server that never answers `initialize`, or one that stops answering
//! requests is killed (with its whole process group) and restarted after an
//! exponential backoff, at most `Policy::LSP.max_restarts` times in its
//! window; then it stays stopped with a clear status-bar message.
//!
//! Editor state lives in `AppState`, not in the server, so it survives a
//! crash: the new server gets every open file again through `sync`.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use daedalus_core::lsp::{InsightKind, ServerSpec};
use daedalus_core::state::ServerPhase;
use daedalus_core::supervisor::{Policy, Supervisor, Verdict};
use daedalus_core::{AppState, Command, Language};

use crate::language_server::LanguageServer;

pub struct SupervisedServer {
    language: Language,
    spec: ServerSpec,
    root: PathBuf,
    repaint: Arc<dyn Fn() + Send + Sync>,
    /// `None` while waiting to restart.
    server: Option<LanguageServer>,
    sup: Supervisor,
    name: String,
}

impl SupervisedServer {
    pub fn start(
        language: Language,
        spec: &ServerSpec,
        root: PathBuf,
        repaint: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, String> {
        Self::start_with(language, spec, root, repaint, Policy::LSP)
    }

    pub fn start_with(
        language: Language,
        spec: &ServerSpec,
        root: PathBuf,
        repaint: impl Fn() + Send + Sync + 'static,
        policy: Policy,
    ) -> Result<Self, String> {
        let repaint: Arc<dyn Fn() + Send + Sync> = Arc::new(repaint);
        let mut s = Self {
            language,
            spec: spec.clone(),
            root,
            repaint,
            server: None,
            sup: Supervisor::new(policy, Instant::now()),
            name: String::new(),
        };
        let server = s.launch()?;
        s.name = server.name().to_owned();
        s.server = Some(server);
        Ok(s)
    }

    fn launch(&self) -> Result<LanguageServer, String> {
        let wake = self.repaint.clone();
        let mut server =
            LanguageServer::start(self.language, &self.spec, self.root.clone(), move || wake())?;
        server.set_request_timeout(self.sup.policy.request_timeout);
        Ok(server)
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    fn phase(&self, phase: ServerPhase) -> Command {
        Command::ServerState {
            language: self.language,
            name: self.name.clone(),
            phase,
        }
    }

    /// Handle what arrived, watch for crashes and hangs, restart when due.
    /// Returns false once the supervisor gave up (the server is gone).
    pub fn poll(&mut self, out: &mut Vec<Command>) -> bool {
        let now = Instant::now();
        let Some(server) = &mut self.server else {
            if self.sup.due(now) {
                return self.restart(now, out);
            }
            return true;
        };
        let alive = server.poll(out);
        if server.is_ready() {
            self.sup.ready();
        }
        let policy = self.sup.policy;
        let failure = if !alive {
            let last = server.last_stderr();
            Some(if last.is_empty() {
                "exited".to_owned()
            } else {
                format!("exited: {last}")
            })
        } else if self.sup.start_timed_out(now) {
            Some(format!(
                "no answer to initialize within {} s",
                policy.start_timeout.as_secs()
            ))
        } else {
            let unanswered = server.expire_requests(now, out);
            (unanswered >= policy.hung_after)
                .then(|| format!("stopped answering ({unanswered} requests timed out)"))
        };
        let Some(why) = failure else {
            return true;
        };
        if let Some(dead) = self.server.take() {
            // Killing the group waits a little; not on the frame.
            let _ = std::thread::Builder::new()
                .name("daedalus-lsp-kill".into())
                .spawn(move || dead.kill());
        }
        self.after_crash(now, &why, out)
    }

    fn after_crash(&mut self, now: Instant, why: &str, out: &mut Vec<Command>) -> bool {
        match self.sup.crashed(now, why) {
            Verdict::Restart { after, .. } => {
                out.push(self.phase(ServerPhase::Stopped(self.sup.restarting_text(why))));
                // Wake the UI when the restart is due.
                let wake = self.repaint.clone();
                let _ = std::thread::Builder::new()
                    .name("daedalus-lsp-backoff".into())
                    .spawn(move || {
                        std::thread::sleep(after);
                        wake();
                    });
                true
            }
            Verdict::GiveUp(msg) => {
                out.push(self.phase(ServerPhase::Stopped(msg)));
                false
            }
        }
    }

    fn restart(&mut self, now: Instant, out: &mut Vec<Command>) -> bool {
        match self.launch() {
            Ok(server) => {
                self.sup.started(now);
                self.server = Some(server);
                out.push(self.phase(ServerPhase::Starting));
                true
            }
            Err(e) => self.after_crash(now, &e, out),
        }
    }

    /// See [`LanguageServer::sync`]; nothing while restarting.
    pub fn sync(&mut self, state: &AppState) -> bool {
        self.server.as_mut().is_some_and(|s| s.sync(state))
    }

    /// See [`LanguageServer::insight`]; false while restarting (the caller
    /// answers "nothing").
    #[allow(clippy::too_many_arguments)]
    pub fn insight(
        &mut self,
        state: &AppState,
        kind: InsightKind,
        seq: u64,
        path: &std::path::Path,
        at: (usize, usize, &str),
        trigger: Option<char>,
        new_name: Option<&str>,
    ) -> bool {
        self.server
            .as_mut()
            .is_some_and(|s| s.insight(state, kind, seq, path, at, trigger, new_name))
    }

    pub fn shutdown(self) {
        if let Some(s) = self.server {
            s.shutdown();
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use daedalus_core::state::EditorTab;
    use std::time::Duration;

    /// A fake server: logs what it is sent, answers `initialize` (id 1),
    /// then exits with an error after `life` seconds (`hang`: never exits,
    /// never answers anything else).
    fn fake_server(dir: &std::path::Path, life: &str) -> ServerSpec {
        let script = format!(
            "exec 3<&0; cat <&3 >> '{log}' & \
             body='{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{{\"capabilities\":{{}}}}}}'; \
             printf 'Content-Length: %d\\r\\n\\r\\n%s' \"${{#body}}\" \"$body\"; \
             echo 'fake: about to crash' >&2; \
             sleep {life}; exit 3",
            log = dir.join("in.log").display()
        );
        ServerSpec {
            program: "sh".into(),
            args: vec!["-c".into(), script],
        }
    }

    fn fast() -> Policy {
        Policy {
            start_timeout: Duration::from_secs(5),
            request_timeout: Duration::from_millis(150),
            hung_after: 2,
            max_restarts: 2,
            window: Duration::from_secs(60),
            backoff_base: Duration::from_millis(20),
            backoff_max: Duration::from_millis(80),
        }
    }

    fn phases(out: &[Command]) -> Vec<ServerPhase> {
        out.iter()
            .filter_map(|c| match c {
                Command::ServerState { phase, .. } => Some(phase.clone()),
                _ => None,
            })
            .collect()
    }

    fn setup(name: &str) -> (PathBuf, AppState) {
        let dir = std::env::temp_dir().join(format!("daedalus-sup-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let file = dir.join("main.rs");
        std::fs::write(&file, "fn main() {}\n").unwrap();
        let mut state = AppState::default();
        state.project.root = Some(dir.clone());
        state.open_tab(EditorTab::open(&file).unwrap());
        (dir, state)
    }

    #[test]
    fn crashing_server_restarts_with_open_files_then_stops() {
        let (dir, state) = setup("crash");
        let spec = fake_server(&dir, "0.4");
        let mut s = SupervisedServer::start_with(Language::Rust, &spec, dir.clone(), || {}, fast())
            .unwrap();
        let mut all = Vec::new();
        let deadline = Instant::now() + Duration::from_secs(20);
        let gave_up = loop {
            assert!(
                Instant::now() < deadline,
                "never gave up: {:?}",
                phases(&all)
            );
            let mut out = Vec::new();
            let alive = s.poll(&mut out);
            s.sync(&state);
            all.extend(out);
            if !alive {
                break true;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert!(gave_up);
        let ph = phases(&all);
        let ready = ph
            .iter()
            .filter(|p| **p == ServerPhase::Running(String::new()))
            .count();
        assert_eq!(ready, 3, "first start + 2 restarts became ready: {ph:?}");
        let texts: Vec<String> = ph
            .iter()
            .filter_map(|p| match p {
                ServerPhase::Stopped(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        assert!(
            texts
                .iter()
                .any(|t| t.starts_with("restarting… (attempt 1 of 2")),
            "{texts:?}"
        );
        assert!(
            texts.last().unwrap().starts_with("stopped after 3 crashes"),
            "{texts:?}"
        );
        assert!(
            texts.last().unwrap().contains("about to crash"),
            "{texts:?}"
        );
        // Each server got the open file: editor state outlived the crashes.
        let log = std::fs::read_to_string(dir.join("in.log")).unwrap_or_default();
        assert_eq!(log.matches("textDocument/didOpen").count(), 3, "{log}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn hung_server_requests_time_out_and_it_is_restarted() {
        let (dir, state) = setup("hang");
        let spec = fake_server(&dir, "600");
        let mut s = SupervisedServer::start_with(Language::Rust, &spec, dir.clone(), || {}, fast())
            .unwrap();
        let path = dir.join("main.rs");
        let mut all = Vec::new();
        let mut asked = 0u64;
        let deadline = Instant::now() + Duration::from_secs(20);
        while Instant::now() < deadline {
            let mut out = Vec::new();
            s.poll(&mut out);
            all.extend(out);
            if asked < 2
                && s.insight(
                    &state,
                    InsightKind::Hover,
                    asked + 1,
                    &path,
                    (0, 3, "fn main() {}"),
                    None,
                    None,
                )
            {
                asked += 1;
            }
            if phases(&all)
                .iter()
                .any(|p| matches!(p, ServerPhase::Stopped(t) if t.contains("stopped answering")))
            {
                break;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        // Both requests were answered with "nothing" so the editor stopped waiting.
        let empty: Vec<u64> = all
            .iter()
            .filter_map(|c| match c {
                Command::InsightResult { seq, .. } => Some(*seq),
                _ => None,
            })
            .collect();
        assert_eq!(empty, [1, 2]);
        assert!(
            phases(&all)
                .iter()
                .any(|p| matches!(p, ServerPhase::Stopped(t) if t.starts_with("restarting… (attempt 1 of 2; stopped answering"))),
            "{:?}",
            phases(&all)
        );
        s.shutdown();
        let _ = std::fs::remove_dir_all(dir);
    }
}
