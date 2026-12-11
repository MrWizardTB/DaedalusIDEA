//! Talking to the local model server: list models, chat with streaming.
//!
//! Every request goes through [`Client`], whose constructor refuses when AI
//! is off or the endpoint is not this computer, and then through a
//! [`Transport`] (the system `curl` in the IDE, a recorder in tests). The
//! curl transport starts `curl` via `lsp::tool_command` (no shell), sends
//! the request body on stdin (never on the command line, where other users
//! could read it), ignores `~/.curlrc` and proxies, follows no redirects
//! and is killed by [`Cancel::cancel`].

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use daedalus_services::ai_config::{AiBackend, AiConfig};
use serde_json::{Value, json};

use crate::endpoint::{self, LocalEndpoint, LoopbackHost};
use crate::{AiError, Message};

/// Marker curl appends after the body (`--write-out`): the HTTP status.
const STATUS_MARK: &str = "@@daedalus-http-status:";

/// Cancels a running request: sets the flag and kills the curl child.
#[derive(Clone, Default)]
pub struct Cancel {
    inner: Arc<CancelInner>,
}

#[derive(Default)]
struct CancelInner {
    flag: AtomicBool,
    child: Mutex<Option<Child>>,
}

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.inner.flag.store(true, Ordering::SeqCst);
        if let Ok(mut child) = self.inner.child.lock()
            && let Some(c) = child.as_mut()
        {
            let _ = c.kill();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.inner.flag.load(Ordering::SeqCst)
    }

    fn hold(&self, child: Child) {
        if let Ok(mut slot) = self.inner.child.lock() {
            *slot = Some(child);
        }
        // Cancelled while the process was starting.
        if self.is_cancelled() {
            self.cancel();
        }
    }

    fn release(&self) -> Option<Child> {
        self.inner.child.lock().ok().and_then(|mut c| c.take())
    }
}

/// One HTTP request to the local server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HttpRequest {
    /// Built by [`LocalEndpoint::url`]; checked again before sending.
    pub url: String,
    /// JSON body (POST) or `None` (GET).
    pub body: Option<String>,
    pub timeout_s: u32,
}

/// Sends requests; streams the response body line by line.
pub trait Transport: Send + Sync {
    /// Returns the HTTP status. `on_line` gets each body line as it
    /// arrives.
    fn send(
        &self,
        req: &HttpRequest,
        cancel: &Cancel,
        on_line: &mut dyn FnMut(&str),
    ) -> Result<u16, AiError>;
}

/// The system `curl`.
#[derive(Clone, Copy, Debug, Default)]
pub struct CurlTransport;

/// Proxy variables curl would otherwise honour (`--noproxy '*'` also
/// covers them; removed as well so nothing else in the chain sees them).
const PROXY_ENV: &[&str] = &[
    "http_proxy",
    "https_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "all_proxy",
    "CURL_HOME",
];

/// curl's arguments for `req` (the body, if any, goes on stdin).
pub fn curl_args(req: &HttpRequest) -> Result<Vec<String>, AiError> {
    let ep = endpoint::parse(&req.url).map_err(|e| AiError::NotLocal(req.url.clone(), e))?;
    let mut args: Vec<String> = [
        // First: ignore ~/.curlrc (it could add a proxy or another host).
        "-q",
        "-sS",
        "-N",
        "--noproxy",
        "*",
        "--proto",
        "=http,https",
        "--max-redirs",
        "0",
        "--connect-timeout",
        "3",
    ]
    .map(String::from)
    .to_vec();
    args.push("--max-time".into());
    args.push(req.timeout_s.clamp(1, 3600).to_string());
    if ep.host == LoopbackHost::Localhost {
        // `localhost` means this computer whatever /etc/hosts says.
        args.push("--resolve".into());
        args.push(format!("localhost:{}:127.0.0.1", ep.port));
    }
    args.push("-w".into());
    args.push(format!("\n{STATUS_MARK}%{{http_code}}\n"));
    if req.body.is_some() {
        args.extend(
            [
                "-X",
                "POST",
                "-H",
                "Content-Type: application/json",
                "-H",
                "Expect:",
                "--data-binary",
                "@-",
            ]
            .map(String::from),
        );
    }
    // Rebuilt from the checked parts, not the text that was passed in.
    args.push(ep.url("").trim_end_matches('/').to_owned());
    Ok(args)
}

impl Transport for CurlTransport {
    fn send(
        &self,
        req: &HttpRequest,
        cancel: &Cancel,
        on_line: &mut dyn FnMut(&str),
    ) -> Result<u16, AiError> {
        let args = curl_args(req)?;
        if cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        let mut cmd = daedalus_services::lsp::tool_command("curl");
        for k in PROXY_ENV {
            cmd.env_remove(k);
        }
        cmd.args(&args)
            .stdin(if req.body.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = cmd
            .spawn()
            .map_err(|e| AiError::CurlMissing(e.to_string()))?;
        SPAWNED.fetch_add(1, Ordering::SeqCst);
        let stdin = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        cancel.hold(child);
        if let (Some(mut w), Some(body)) = (stdin, req.body.clone()) {
            // A server that closes early makes this fail: the exit code
            // tells what happened.
            std::thread::spawn(move || {
                let _ = w.write_all(body.as_bytes());
            });
        }
        let err_reader = stderr.map(|mut e| {
            std::thread::spawn(move || {
                let mut s = String::new();
                let _ = e.by_ref().take(64 * 1024).read_to_string(&mut s);
                s
            })
        });
        let mut status = 0u16;
        if let Some(out) = stdout {
            let mut reader = BufReader::new(out);
            let mut buf = Vec::new();
            loop {
                buf.clear();
                match reader.read_until(b'\n', &mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {}
                }
                let line = String::from_utf8_lossy(&buf);
                let line = line.trim_end_matches(['\r', '\n']);
                if let Some(code) = line.strip_prefix(STATUS_MARK) {
                    status = code.trim().parse().unwrap_or(0);
                } else if !line.is_empty() && !cancel.is_cancelled() {
                    on_line(line);
                }
            }
        }
        let exit = cancel.release().and_then(|mut c| c.wait().ok());
        let stderr = err_reader.and_then(|h| h.join().ok()).unwrap_or_default();
        if cancel.is_cancelled() {
            return Err(AiError::Cancelled);
        }
        match exit.and_then(|e| e.code()) {
            Some(0) => Ok(status),
            Some(7) => Err(AiError::NoServer(endpoint_label(&req.url))),
            Some(28) => Err(AiError::Timeout(req.timeout_s)),
            Some(code) => Err(AiError::Server(format!(
                "curl exited with {code}: {}",
                stderr.trim()
            ))),
            None => Err(AiError::Cancelled),
        }
    }
}

fn endpoint_label(url: &str) -> String {
    endpoint::parse(url)
        .map(|e| {
            let mut e = e;
            e.base_path.clear();
            e.display()
        })
        .unwrap_or_else(|_| url.to_owned())
}

/// Processes the curl transport has started (tests check that a refused
/// request starts none).
static SPAWNED: AtomicUsize = AtomicUsize::new(0);

pub fn processes_started() -> usize {
    SPAWNED.load(Ordering::SeqCst)
}

/// What a chat produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatOutcome {
    /// The model that answered.
    pub model: String,
    pub text: String,
}

/// A checked connection to the local model server.
pub struct Client<'t> {
    cfg: AiConfig,
    endpoint: LocalEndpoint,
    transport: &'t dyn Transport,
}

impl<'t> Client<'t> {
    /// Refuses when AI is off or the endpoint is not this computer; no
    /// process is started either way.
    pub fn new(cfg: &AiConfig, transport: &'t dyn Transport) -> Result<Self, AiError> {
        if !cfg.enabled {
            return Err(AiError::Off);
        }
        let endpoint = endpoint::parse(&cfg.endpoint)
            .map_err(|e| AiError::NotLocal(cfg.endpoint.clone(), e))?;
        Ok(Self {
            cfg: cfg.clone(),
            endpoint,
            transport,
        })
    }

    pub fn endpoint(&self) -> &LocalEndpoint {
        &self.endpoint
    }

    fn request(&self, route: &str, body: Option<Value>, timeout_s: u32) -> HttpRequest {
        HttpRequest {
            url: self.endpoint.url(route),
            body: body.map(|b| b.to_string()),
            timeout_s,
        }
    }

    /// Models the server offers (Ollama `/api/tags`, else `/v1/models`).
    pub fn list_models(&self, cancel: &Cancel) -> Result<Vec<String>, AiError> {
        let route = match self.cfg.backend {
            AiBackend::Ollama => "/api/tags",
            AiBackend::LlamaCpp | AiBackend::OpenAiCompatibleLocal => "/v1/models",
        };
        let req = self.request(route, None, self.cfg.timeout_s.clamp(1, 30));
        let mut body = String::new();
        let status = self.transport.send(&req, cancel, &mut |l| {
            body.push_str(l);
            body.push('\n');
        })?;
        if status == 404 {
            return Err(AiError::Server(format!(
                "{} has no {route}: is it a {} server?",
                self.endpoint,
                self.cfg.backend.label()
            )));
        }
        if !(200..300).contains(&status) {
            return Err(AiError::Server(format!(
                "HTTP {status}: {}",
                error_text(&body).unwrap_or_else(|| body.trim().chars().take(200).collect())
            )));
        }
        parse_models(&body)
    }

    /// The configured model, or the first one the server lists.
    pub fn resolve_model(&self, cancel: &Cancel) -> Result<String, AiError> {
        let m = self.cfg.model.trim();
        if !m.is_empty() {
            // A local server can still forward a model to a cloud service
            // (Ollama's `…-cloud` models run on ollama.com).
            if is_cloud_model(m) {
                return Err(AiError::CloudModel(m.to_owned()));
            }
            return Ok(m.to_owned());
        }
        self.list_models(cancel)?
            .into_iter()
            .next()
            .ok_or(AiError::NoModels)
    }

    /// Ask the model; `on_chunk` gets the answer as it streams in.
    pub fn chat(
        &self,
        messages: &[Message],
        cancel: &Cancel,
        on_chunk: &mut dyn FnMut(&str),
    ) -> Result<ChatOutcome, AiError> {
        let model = self.resolve_model(cancel)?;
        let msgs: Vec<Value> = messages
            .iter()
            .map(|m| json!({"role": m.role.as_str(), "content": m.content}))
            .collect();
        let (route, body) = match self.cfg.backend {
            AiBackend::Ollama => (
                "/api/chat",
                json!({"model": model, "messages": msgs, "stream": true}),
            ),
            AiBackend::LlamaCpp | AiBackend::OpenAiCompatibleLocal => (
                "/v1/chat/completions",
                json!({"model": model, "messages": msgs, "stream": true}),
            ),
        };
        let req = self.request(route, Some(body), self.cfg.timeout_s);
        let mut text = String::new();
        let mut error: Option<String> = None;
        let mut raw = String::new();
        let ollama = self.cfg.backend == AiBackend::Ollama;
        let status = self.transport.send(&req, cancel, &mut |line| {
            let parsed = if ollama {
                parse_ollama_line(line)
            } else {
                parse_sse_line(line)
            };
            match parsed {
                Stream::Chunk(c) => {
                    text.push_str(&c);
                    on_chunk(&c);
                }
                Stream::Error(e) => error = Some(e),
                Stream::Done | Stream::Skip => {}
                Stream::Unknown => {
                    if raw.len() < 2000 {
                        raw.push_str(line);
                        raw.push('\n');
                    }
                }
            }
        })?;
        let not_found = |e: &str| {
            let e = e.to_lowercase();
            e.contains("not found") || e.contains("no such model") || e.contains("does not exist")
        };
        if let Some(e) = error {
            if status == 404 || not_found(&e) {
                return Err(AiError::ModelNotFound(model));
            }
            return Err(AiError::Server(e));
        }
        if status == 404 {
            let detail = error_text(&raw).unwrap_or_default();
            if detail.is_empty() || not_found(&detail) {
                return Err(AiError::ModelNotFound(model));
            }
            return Err(AiError::Server(detail));
        }
        if !(200..300).contains(&status) {
            return Err(AiError::Server(format!(
                "HTTP {status}: {}",
                error_text(&raw).unwrap_or_else(|| raw.trim().chars().take(200).collect())
            )));
        }
        if text.is_empty() && !raw.trim().is_empty() {
            return Err(AiError::BadResponse(raw.chars().take(200).collect()));
        }
        Ok(ChatOutcome { model, text })
    }
}

/// One line of a streamed answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stream {
    Chunk(String),
    Done,
    Error(String),
    /// Nothing to show (empty delta, SSE comment, role-only delta).
    Skip,
    /// Not part of the stream protocol (kept for error messages).
    Unknown,
}

/// Ollama `/api/chat` NDJSON: `{"message":{"content":"…"},"done":false}`.
pub fn parse_ollama_line(line: &str) -> Stream {
    let Ok(v) = serde_json::from_str::<Value>(line) else {
        return Stream::Unknown;
    };
    if let Some(e) = v.get("error") {
        return Stream::Error(value_text(e));
    }
    let chunk = v
        .pointer("/message/content")
        .or_else(|| v.get("response"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if !chunk.is_empty() {
        return Stream::Chunk(chunk.to_owned());
    }
    if v.get("done").and_then(Value::as_bool) == Some(true) {
        return Stream::Done;
    }
    if v.get("message").is_some() {
        Stream::Skip
    } else {
        Stream::Unknown
    }
}

/// OpenAI-style server-sent events: `data: {"choices":[{"delta":{"content":"…"}}]}`.
pub fn parse_sse_line(line: &str) -> Stream {
    if line.starts_with(':') || line.starts_with("event:") || line.starts_with("id:") {
        return Stream::Skip;
    }
    let Some(data) = line.strip_prefix("data:") else {
        // A plain JSON error body (not an event).
        return match serde_json::from_str::<Value>(line) {
            Ok(v) if v.get("error").is_some() => Stream::Error(value_text(&v["error"])),
            _ => Stream::Unknown,
        };
    };
    let data = data.trim();
    if data == "[DONE]" {
        return Stream::Done;
    }
    let Ok(v) = serde_json::from_str::<Value>(data) else {
        return Stream::Unknown;
    };
    if let Some(e) = v.get("error") {
        return Stream::Error(value_text(e));
    }
    let chunk = v
        .pointer("/choices/0/delta/content")
        .or_else(|| v.pointer("/choices/0/text"))
        .or_else(|| v.pointer("/choices/0/message/content"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if chunk.is_empty() {
        Stream::Skip
    } else {
        Stream::Chunk(chunk.to_owned())
    }
}

fn value_text(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Object(o) => o
            .get("message")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| v.to_string()),
        other => other.to_string(),
    }
}

fn error_text(body: &str) -> Option<String> {
    body.lines().find_map(|l| {
        let v: Value = serde_json::from_str(l.trim().trim_start_matches("data:").trim()).ok()?;
        v.get("error").map(value_text)
    })
}

/// Whether a model name says it runs in a cloud service rather than on
/// this computer (Ollama's `gpt-oss:120b-cloud`, `…:cloud`).
pub fn is_cloud_model(name: &str) -> bool {
    let n = name.trim().to_ascii_lowercase();
    n.ends_with("-cloud") || n.ends_with(":cloud")
}

/// Model names from `/api/tags` (`models[].name`) or `/v1/models`
/// (`data[].id`).
pub fn parse_models(body: &str) -> Result<Vec<String>, AiError> {
    let v: Value = serde_json::from_str(body.trim())
        .map_err(|_| AiError::BadResponse(body.chars().take(200).collect()))?;
    let names = |arr: Option<&Value>, key: &str| -> Option<Vec<String>> {
        Some(
            arr?.as_array()?
                .iter()
                // Models the server would run elsewhere are not offered.
                .filter(|m| m.get("remote_host").is_none() && m.get("remote_model").is_none())
                .filter_map(|m| m.get(key).and_then(Value::as_str).map(str::to_owned))
                .filter(|n| !is_cloud_model(n))
                .collect(),
        )
    };
    names(v.get("models"), "name")
        .or_else(|| names(v.get("data"), "id"))
        .ok_or_else(|| AiError::BadResponse(body.chars().take(200).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Role;

    /// Records requests; answers with canned lines. Starts no process.
    struct Recorder {
        sent: Mutex<Vec<HttpRequest>>,
        reply: Vec<String>,
        status: u16,
    }

    impl Recorder {
        fn new(status: u16, reply: &[&str]) -> Self {
            Self {
                sent: Mutex::new(Vec::new()),
                reply: reply.iter().map(|s| s.to_string()).collect(),
                status,
            }
        }
    }

    impl Transport for Recorder {
        fn send(
            &self,
            req: &HttpRequest,
            _cancel: &Cancel,
            on_line: &mut dyn FnMut(&str),
        ) -> Result<u16, AiError> {
            assert!(endpoint::is_local_url(&req.url), "{}", req.url);
            self.sent.lock().unwrap().push(req.clone());
            for l in &self.reply {
                on_line(l);
            }
            Ok(self.status)
        }
    }

    fn on(model: &str) -> AiConfig {
        AiConfig {
            enabled: true,
            model: model.into(),
            ..AiConfig::default()
        }
    }

    fn user(text: &str) -> Vec<Message> {
        vec![Message {
            role: Role::User,
            content: text.into(),
        }]
    }

    #[test]
    fn disabled_ai_refuses_and_sends_nothing() {
        let t = Recorder::new(200, &[]);
        let before = processes_started();
        let cfg = AiConfig::default();
        assert!(!cfg.enabled);
        assert!(matches!(Client::new(&cfg, &t), Err(AiError::Off)));
        assert!(matches!(
            Client::new(&cfg, &CurlTransport),
            Err(AiError::Off)
        ));
        assert!(t.sent.lock().unwrap().is_empty());
        assert_eq!(processes_started(), before);
        assert_eq!(
            AiError::Off.to_string(),
            "AI is off. Turn it on in Settings › AI Assistant (local)."
        );
    }

    #[test]
    fn non_local_endpoint_is_refused_before_anything_runs() {
        let t = Recorder::new(200, &[]);
        for ep in [
            "https://api.openai.com",
            "http://127.0.0.1@evil.com",
            "http://192.168.1.10:11434",
        ] {
            let cfg = AiConfig {
                endpoint: ep.into(),
                ..on("m")
            };
            assert!(
                matches!(Client::new(&cfg, &t), Err(AiError::NotLocal(..))),
                "{ep}"
            );
        }
        assert!(t.sent.lock().unwrap().is_empty());
        // The curl transport checks the URL itself too.
        let req = HttpRequest {
            url: "http://example.com/api/tags".into(),
            body: None,
            timeout_s: 5,
        };
        let before = processes_started();
        assert!(matches!(
            CurlTransport.send(&req, &Cancel::new(), &mut |_| {}),
            Err(AiError::NotLocal(..))
        ));
        assert_eq!(processes_started(), before);
    }

    #[test]
    fn curl_arguments_are_locked_down() {
        let req = HttpRequest {
            url: "http://localhost:11434/api/chat".into(),
            body: Some("{}".into()),
            timeout_s: 30,
        };
        let a = curl_args(&req).unwrap();
        assert_eq!(a[0], "-q");
        let has = |x: &str| a.iter().any(|y| y == x);
        assert!(has("--noproxy") && has("*"));
        assert!(has("--resolve") && has("localhost:11434:127.0.0.1"));
        assert!(has("@-"), "body on stdin");
        assert!(!has("-L") && !has("--location"));
        assert!(!a.iter().any(|x| x.contains("{}")), "no body in argv");
        assert_eq!(a.last().unwrap(), "http://localhost:11434/api/chat");
    }

    #[test]
    fn ollama_chat_streams_chunks() {
        let t = Recorder::new(
            200,
            &[
                r#"{"model":"m","message":{"role":"assistant","content":"Hel"},"done":false}"#,
                r#"{"model":"m","message":{"role":"assistant","content":"lo"},"done":false}"#,
                r#"{"model":"m","message":{"role":"assistant","content":""},"done":true}"#,
            ],
        );
        let c = Client::new(&on("m"), &t).unwrap();
        let mut got = Vec::new();
        let out = c
            .chat(&user("hi"), &Cancel::new(), &mut |s| got.push(s.to_owned()))
            .unwrap();
        assert_eq!(got, ["Hel", "lo"]);
        assert_eq!(out.text, "Hello");
        let sent = t.sent.lock().unwrap();
        assert_eq!(sent[0].url, "http://127.0.0.1:11434/api/chat");
        let body: Value = serde_json::from_str(sent[0].body.as_ref().unwrap()).unwrap();
        assert_eq!(body["model"], "m");
        assert_eq!(body["messages"][0]["content"], "hi");
    }

    #[test]
    fn openai_compatible_chat_streams_chunks() {
        let t = Recorder::new(
            200,
            &[
                r#"data: {"choices":[{"delta":{"role":"assistant"}}]}"#,
                r#"data: {"choices":[{"delta":{"content":"A"}}]}"#,
                ": keep-alive",
                r#"data: {"choices":[{"delta":{"content":"B"}}]}"#,
                "data: [DONE]",
            ],
        );
        let cfg = AiConfig {
            backend: AiBackend::LlamaCpp,
            endpoint: "http://127.0.0.1:8080".into(),
            ..on("local")
        };
        let c = Client::new(&cfg, &t).unwrap();
        let out = c.chat(&user("x"), &Cancel::new(), &mut |_| {}).unwrap();
        assert_eq!(out.text, "AB");
        assert_eq!(
            t.sent.lock().unwrap()[0].url,
            "http://127.0.0.1:8080/v1/chat/completions"
        );
    }

    #[test]
    fn missing_model_is_named() {
        let t = Recorder::new(
            404,
            &[r#"{"error":"model \"nope\" not found, try pulling it first"}"#],
        );
        let c = Client::new(&on("nope"), &t).unwrap();
        let e = c.chat(&user("x"), &Cancel::new(), &mut |_| {}).unwrap_err();
        assert_eq!(e, AiError::ModelNotFound("nope".into()));
        assert!(e.to_string().starts_with("Model not found: nope."));
    }

    #[test]
    fn empty_model_uses_the_first_listed() {
        let t = Recorder::new(200, &[r#"{"models":[{"name":"qwen:1b"},{"name":"b"}]}"#]);
        let c = Client::new(&on(""), &t).unwrap();
        assert_eq!(c.resolve_model(&Cancel::new()).unwrap(), "qwen:1b");
        let none = Recorder::new(200, &[r#"{"models":[]}"#]);
        let c = Client::new(&on(""), &none).unwrap();
        assert_eq!(c.resolve_model(&Cancel::new()), Err(AiError::NoModels));
    }

    #[test]
    fn cloud_models_are_never_used() {
        let t = Recorder::new(200, &[]);
        for m in ["gpt-oss:120b-cloud", "qwen3-coder:480b-cloud", "x:cloud"] {
            let c = Client::new(&on(m), &t).unwrap();
            let e = c.chat(&user("x"), &Cancel::new(), &mut |_| {}).unwrap_err();
            assert_eq!(e, AiError::CloudModel(m.into()));
        }
        assert!(t.sent.lock().unwrap().is_empty());
        // Not offered or auto-picked from the server's list either.
        let list = r#"{"models":[{"name":"big:120b-cloud"},{"name":"remote:1b","remote_host":"https://ollama.com:443","remote_model":"remote"},{"name":"local:1b"}]}"#;
        assert_eq!(parse_models(list).unwrap(), ["local:1b"]);
        let t = Recorder::new(200, &[list]);
        let c = Client::new(&on(""), &t).unwrap();
        assert_eq!(c.resolve_model(&Cancel::new()).unwrap(), "local:1b");
        assert!(!is_cloud_model("cloudy:7b"));
    }

    #[test]
    fn model_lists_of_both_kinds_parse() {
        assert_eq!(
            parse_models(r#"{"object":"list","data":[{"id":"a"},{"id":"b"}]}"#).unwrap(),
            ["a", "b"]
        );
        assert!(parse_models("<html>").is_err());
    }
}
