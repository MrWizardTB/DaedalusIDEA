//! Language Server Protocol client state (transport-agnostic).
//!
//! [`LspClient`] builds outgoing JSON-RPC messages and interprets incoming
//! ones; the app layer owns the server process and moves bytes. Framing is
//! handled by [`encode`] / [`Decoder`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use lsp_types::{
    NumberOrString, ProgressParams, ProgressParamsValue, PublishDiagnosticsParams, WorkDoneProgress,
};
use serde_json::{Value, json};

use crate::language::Language;

// ---- framing -------------------------------------------------------------------

/// `Content-Length` framed message bytes.
pub fn encode(msg: &Value) -> Vec<u8> {
    let body = msg.to_string();
    let mut out = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
    out.extend_from_slice(body.as_bytes());
    out
}

/// Incremental decoder for a byte stream of framed messages.
#[derive(Debug, Default)]
pub struct Decoder {
    buf: Vec<u8>,
}

impl Decoder {
    pub fn push(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    /// Next complete message, if one is buffered.
    pub fn next_message(&mut self) -> Option<Result<Value, String>> {
        let header_end = self.buf.windows(4).position(|w| w == b"\r\n\r\n")?;
        let header = String::from_utf8_lossy(&self.buf[..header_end]).into_owned();
        let len = header.lines().find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim()
                .eq_ignore_ascii_case("content-length")
                .then(|| v.trim().parse::<usize>().ok())
                .flatten()
        });
        let Some(len) = len else {
            // Unparseable header: drop it and resynchronise.
            self.buf.drain(..header_end + 4);
            return Some(Err(format!("bad LSP header: {header}")));
        };
        let start = header_end + 4;
        if self.buf.len() < start + len {
            return None;
        }
        let body: Vec<u8> = self.buf.drain(..start + len).skip(start).collect();
        Some(serde_json::from_slice(&body).map_err(|e| e.to_string()))
    }
}

// ---- URIs -------------------------------------------------------------------------

/// `file://` URI for an absolute path (percent-encoding reserved bytes).
pub fn path_to_uri(path: &Path) -> String {
    let s = path.to_string_lossy().replace('\\', "/");
    let mut out = String::from("file://");
    if !s.starts_with('/') {
        out.push('/'); // Windows drive paths: file:///C:/…
    }
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b':' if out.len() <= 10 => out.push(':'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let mut bytes = Vec::with_capacity(rest.len());
    let raw = rest.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'%' && i + 2 < raw.len() {
            let hex = std::str::from_utf8(&raw[i + 1..i + 3]).ok()?;
            bytes.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            bytes.push(raw[i]);
            i += 1;
        }
    }
    let s = String::from_utf8(bytes).ok()?;
    // file:///C:/x → C:/x on Windows.
    let s = if s.len() > 3 && s.as_bytes()[2] == b':' && s.starts_with('/') {
        s[1..].to_owned()
    } else {
        s
    };
    Some(PathBuf::from(s))
}

// ---- diagnostics ----------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// How a diagnostic's columns are counted (negotiated with the server).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnUnit {
    Utf8,
    Utf16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub path: PathBuf,
    /// Zero-based.
    pub line: usize,
    pub col: usize,
    pub end_line: usize,
    pub end_col: usize,
    pub unit: ColumnUnit,
    pub severity: Severity,
    pub message: String,
    pub source: Option<String>,
    pub code: Option<String>,
}

/// Convert a column in `unit`s to a char column within `line`.
pub fn char_col(line: &str, col: usize, unit: ColumnUnit) -> usize {
    let mut units = 0;
    for (i, c) in line.chars().enumerate() {
        if units >= col {
            return i;
        }
        units += match unit {
            ColumnUnit::Utf8 => c.len_utf8(),
            ColumnUnit::Utf16 => c.len_utf16(),
        };
    }
    line.chars().count()
}

// ---- client ----------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LspEvent {
    /// Write this message to the server.
    Send(Value),
    /// `initialize` completed; documents can be opened.
    Ready,
    Diagnostics {
        path: PathBuf,
        items: Vec<Diagnostic>,
    },
    /// Human-readable progress ("Indexing 12/40"); empty when idle.
    Status(String),
    /// Server error reply or log line worth showing.
    Error(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServerState {
    Starting,
    Ready,
    ShuttingDown,
}

#[derive(Clone, Copy, Debug)]
struct DocState {
    version: i32,
    /// Buffer version last sent.
    synced: u64,
}

#[derive(Debug)]
pub struct LspClient {
    pub language: Language,
    pub root: PathBuf,
    pub state: ServerState,
    pub unit: ColumnUnit,
    next_id: i64,
    pending: HashMap<i64, String>,
    docs: HashMap<PathBuf, DocState>,
    progress: HashMap<String, String>,
}

impl LspClient {
    pub fn new(language: Language, root: &Path) -> Self {
        Self {
            language,
            root: root.to_path_buf(),
            state: ServerState::Starting,
            unit: ColumnUnit::Utf16,
            next_id: 1,
            pending: HashMap::new(),
            docs: HashMap::new(),
            progress: HashMap::new(),
        }
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next_id;
        self.next_id += 1;
        self.pending.insert(id, method.to_owned());
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
    }

    fn notification(method: &str, params: Value) -> Value {
        json!({"jsonrpc": "2.0", "method": method, "params": params})
    }

    pub fn initialize(&mut self, process_id: u32) -> Value {
        let root_uri = path_to_uri(&self.root);
        let name = self
            .root
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let options = self.initialization_options();
        self.request(
            "initialize",
            json!({
                "processId": process_id,
                "clientInfo": {"name": "daedalusIDEA", "version": env!("CARGO_PKG_VERSION")},
                "rootUri": root_uri,
                "workspaceFolders": [{"uri": root_uri, "name": name}],
                "capabilities": {
                    "general": {"positionEncodings": ["utf-8", "utf-16"]},
                    "window": {"workDoneProgress": true},
                    "textDocument": {
                        "synchronization": {"didSave": true, "dynamicRegistration": false},
                        "publishDiagnostics": {"relatedInformation": false, "versionSupport": true}
                    },
                    "workspace": {"configuration": true, "workspaceFolders": true}
                },
                "initializationOptions": options
            }),
        )
    }

    /// Server-specific options; only rust-analyzer needs any today.
    fn initialization_options(&self) -> Value {
        match self.language {
            Language::Rust => json!({
                "checkOnSave": true,
                "check": {"command": "check"},
                "diagnostics": {"enable": true}
            }),
            _ => Value::Null,
        }
    }

    pub fn shutdown(&mut self) -> Vec<Value> {
        self.state = ServerState::ShuttingDown;
        let req = self.request("shutdown", Value::Null);
        vec![req, Self::notification("exit", Value::Null)]
    }

    pub fn is_open(&self, path: &Path) -> bool {
        self.docs.contains_key(path)
    }

    /// Buffer version last sent for `path`.
    pub fn synced_version(&self, path: &Path) -> Option<u64> {
        self.docs.get(path).map(|d| d.synced)
    }

    pub fn open_paths(&self) -> Vec<PathBuf> {
        self.docs.keys().cloned().collect()
    }

    pub fn did_open(&mut self, path: &Path, text: &str, buffer_version: u64) -> Value {
        self.docs.insert(
            path.to_path_buf(),
            DocState {
                version: 1,
                synced: buffer_version,
            },
        );
        Self::notification(
            "textDocument/didOpen",
            json!({"textDocument": {
                "uri": path_to_uri(path),
                "languageId": Language::from_path(path).lsp_id(path),
                "version": 1,
                "text": text
            }}),
        )
    }

    /// Full-text change (the server's sync kind is not inspected; every
    /// server accepts full text).
    pub fn did_change(&mut self, path: &Path, text: &str, buffer_version: u64) -> Option<Value> {
        let doc = self.docs.get_mut(path)?;
        doc.version += 1;
        doc.synced = buffer_version;
        Some(Self::notification(
            "textDocument/didChange",
            json!({
                "textDocument": {"uri": path_to_uri(path), "version": doc.version},
                "contentChanges": [{"text": text}]
            }),
        ))
    }

    pub fn did_save(&self, path: &Path) -> Option<Value> {
        self.docs.contains_key(path).then(|| {
            Self::notification(
                "textDocument/didSave",
                json!({"textDocument": {"uri": path_to_uri(path)}}),
            )
        })
    }

    pub fn did_close(&mut self, path: &Path) -> Option<Value> {
        self.docs.remove(path).map(|_| {
            Self::notification(
                "textDocument/didClose",
                json!({"textDocument": {"uri": path_to_uri(path)}}),
            )
        })
    }

    fn status(&self) -> String {
        self.progress.values().next().cloned().unwrap_or_default()
    }

    /// Interpret one incoming message.
    pub fn handle(&mut self, msg: Value) -> Vec<LspEvent> {
        let mut out = Vec::new();
        let method = msg.get("method").and_then(Value::as_str).map(str::to_owned);
        let id = msg.get("id").cloned();
        match (method, id) {
            // Response to one of our requests.
            (None, Some(id)) => {
                let method = id.as_i64().and_then(|i| self.pending.remove(&i));
                if let Some(err) = msg.get("error") {
                    let text = err
                        .get("message")
                        .and_then(Value::as_str)
                        .unwrap_or("unknown error");
                    out.push(LspEvent::Error(format!(
                        "{}: {text}",
                        method.as_deref().unwrap_or("request")
                    )));
                } else if method.as_deref() == Some("initialize") {
                    let enc = msg
                        .pointer("/result/capabilities/positionEncoding")
                        .and_then(Value::as_str);
                    self.unit = if enc == Some("utf-8") {
                        ColumnUnit::Utf8
                    } else {
                        ColumnUnit::Utf16
                    };
                    self.state = ServerState::Ready;
                    out.push(LspEvent::Send(Self::notification("initialized", json!({}))));
                    out.push(LspEvent::Ready);
                }
            }
            // Request from the server: answer so it never waits on us.
            (Some(method), Some(id)) => {
                let result = match method.as_str() {
                    "workspace/configuration" => {
                        let n = msg
                            .pointer("/params/items")
                            .and_then(Value::as_array)
                            .map_or(0, Vec::len);
                        Value::Array(vec![Value::Null; n])
                    }
                    _ => Value::Null,
                };
                out.push(LspEvent::Send(
                    json!({"jsonrpc": "2.0", "id": id, "result": result}),
                ));
            }
            (Some(method), None) => match method.as_str() {
                "textDocument/publishDiagnostics" => {
                    if let Some(ev) = self.diagnostics(msg.get("params").cloned()) {
                        out.push(ev);
                    }
                }
                "$/progress" => {
                    if let Some(p) = msg
                        .get("params")
                        .cloned()
                        .and_then(|p| serde_json::from_value::<ProgressParams>(p).ok())
                    {
                        self.progress_update(p);
                        out.push(LspEvent::Status(self.status()));
                    }
                }
                "window/showMessage" => {
                    let kind = msg.pointer("/params/type").and_then(Value::as_i64);
                    if kind == Some(1)
                        && let Some(text) = msg.pointer("/params/message").and_then(Value::as_str)
                    {
                        out.push(LspEvent::Error(text.to_owned()));
                    }
                }
                _ => {}
            },
            (None, None) => {}
        }
        out
    }

    fn progress_update(&mut self, p: ProgressParams) {
        let token = match p.token {
            NumberOrString::Number(n) => n.to_string(),
            NumberOrString::String(s) => s,
        };
        let ProgressParamsValue::WorkDone(wd) = p.value;
        match wd {
            WorkDoneProgress::Begin(b) => {
                let text = match b.message {
                    Some(m) => format!("{} {m}", b.title),
                    None => b.title,
                };
                self.progress.insert(token, text);
            }
            WorkDoneProgress::Report(r) => {
                if let Some(entry) = self.progress.get_mut(&token) {
                    let title = entry.split(' ').next().unwrap_or("").to_owned();
                    *entry = match (r.message, r.percentage) {
                        (Some(m), _) => format!("{title} {m}"),
                        (None, Some(pct)) => format!("{title} {pct}%"),
                        (None, None) => title,
                    };
                }
            }
            WorkDoneProgress::End(_) => {
                self.progress.remove(&token);
            }
        }
    }

    fn diagnostics(&self, params: Option<Value>) -> Option<LspEvent> {
        let p: PublishDiagnosticsParams = serde_json::from_value(params?).ok()?;
        let path = uri_to_path(p.uri.as_str())?;
        let items = p
            .diagnostics
            .into_iter()
            .map(|d| {
                use lsp_types::DiagnosticSeverity as S;
                let severity = match d.severity {
                    Some(S::ERROR) => Severity::Error,
                    Some(S::WARNING) => Severity::Warning,
                    _ => Severity::Info,
                };
                let code = d.code.map(|c| match c {
                    NumberOrString::Number(n) => n.to_string(),
                    NumberOrString::String(s) => s,
                });
                Diagnostic {
                    path: path.clone(),
                    line: d.range.start.line as usize,
                    col: d.range.start.character as usize,
                    end_line: d.range.end.line as usize,
                    end_col: d.range.end.character as usize,
                    unit: self.unit,
                    severity,
                    // First line only; rust-analyzer appends long notes.
                    message: d.message.lines().next().unwrap_or_default().to_owned(),
                    source: d.source,
                    code,
                }
            })
            .collect();
        Some(LspEvent::Diagnostics { path, items })
    }
}

/// How to start a language server: program and arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerSpec {
    pub program: PathBuf,
    pub args: Vec<String>,
}

/// A server that can serve a language, tried in order.
#[derive(Clone, Copy, Debug)]
pub struct ServerCandidate {
    pub exe: &'static str,
    pub args: &'static [&'static str],
}

/// Known servers per language family, most capable first.
pub fn candidates(lang: Language) -> &'static [ServerCandidate] {
    match lang.server_family() {
        Language::Rust => &[ServerCandidate {
            exe: "rust-analyzer",
            args: &[],
        }],
        Language::Kotlin => &[
            ServerCandidate {
                exe: "kotlin-language-server",
                args: &[],
            },
            ServerCandidate {
                exe: "kotlin-lsp",
                args: &["--stdio"],
            },
        ],
        Language::Java => &[ServerCandidate {
            exe: "jdtls",
            args: &[],
        }],
        Language::Python => &[
            ServerCandidate {
                exe: "basedpyright-langserver",
                args: &["--stdio"],
            },
            ServerCandidate {
                exe: "pyright-langserver",
                args: &["--stdio"],
            },
            ServerCandidate {
                exe: "pylsp",
                args: &[],
            },
            ServerCandidate {
                exe: "ruff",
                args: &["server"],
            },
        ],
        Language::TypeScript => &[ServerCandidate {
            exe: "typescript-language-server",
            args: &["--stdio"],
        }],
        Language::Go => &[ServerCandidate {
            exe: "gopls",
            args: &[],
        }],
        Language::Cpp => &[ServerCandidate {
            exe: "clangd",
            args: &["--background-index"],
        }],
        Language::Shell => &[ServerCandidate {
            exe: "bash-language-server",
            args: &["start"],
        }],
        Language::Json => &[ServerCandidate {
            exe: "vscode-json-language-server",
            args: &["--stdio"],
        }],
        Language::Toml => &[ServerCandidate {
            exe: "taplo",
            args: &["lsp", "stdio"],
        }],
        Language::Markdown => &[ServerCandidate {
            exe: "marksman",
            args: &["server"],
        }],
        Language::JavaScript | Language::C | Language::PlainText => &[],
    }
}

/// What to install when no server for `lang` is found.
pub fn install_hint(lang: Language) -> &'static str {
    match lang.server_family() {
        Language::Rust => "rustup component add rust-analyzer",
        Language::Kotlin => "install kotlin-language-server",
        Language::Java => "install Eclipse JDT LS (jdtls)",
        Language::Python => "pip install basedpyright  (or: npm i -g pyright)",
        Language::TypeScript => "npm i -g typescript typescript-language-server",
        Language::Go => "go install golang.org/x/tools/gopls@latest",
        Language::Cpp => "install clangd (apt install clangd)",
        Language::Shell => "npm i -g bash-language-server",
        Language::Json => "npm i -g vscode-langservers-extracted",
        Language::Toml => "cargo install taplo-cli --features lsp",
        Language::Markdown => "install marksman",
        Language::JavaScript | Language::C | Language::PlainText => "",
    }
}

/// Directories searched after `PATH`: where language toolchains put binaries.
fn extra_bin_dirs() -> Vec<PathBuf> {
    let Some(home) = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")) else {
        return Vec::new();
    };
    let home = PathBuf::from(home);
    let mut dirs = vec![
        home.join(".cargo/bin"),
        home.join(".local/bin"),
        home.join("go/bin"),
        home.join(".n/bin"),
        home.join(".npm-global/bin"),
        home.join(".bun/bin"),
    ];
    // rustup toolchains (rust-analyzer ships there), preferring stable.
    if let Ok(rd) = std::fs::read_dir(home.join(".rustup/toolchains")) {
        let mut tc: Vec<PathBuf> = rd.flatten().map(|e| e.path().join("bin")).collect();
        tc.sort_by_key(|p| !p.to_string_lossy().contains("stable"));
        dirs.extend(tc);
    }
    // nvm installs one bin directory per node version; newest first.
    if let Ok(rd) = std::fs::read_dir(home.join(".nvm/versions/node")) {
        let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path().join("bin")).collect();
        v.sort();
        v.reverse();
        dirs.extend(v);
    }
    dirs
}

fn locate(exe: &str, extra: &[PathBuf]) -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        format!("{exe}.exe")
    } else {
        exe.to_owned()
    };
    if let Some(p) = crate::state::which(&exe) {
        return Some(PathBuf::from(p));
    }
    extra.iter().map(|d| d.join(&exe)).find(|p| p.is_file())
}

/// Locate a language server for `lang`.
pub fn find_server(lang: Language) -> Option<ServerSpec> {
    let extra = extra_bin_dirs();
    candidates(lang).iter().find_map(|c| {
        locate(c.exe, &extra).map(|program| ServerSpec {
            program,
            args: c.args.iter().map(|a| (*a).to_owned()).collect(),
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framing_round_trip_across_chunks() {
        let a = json!({"jsonrpc": "2.0", "method": "a", "params": {"x": "é"}});
        let b = json!({"jsonrpc": "2.0", "id": 1, "result": null});
        let mut bytes = encode(&a);
        bytes.extend(encode(&b));
        let mut d = Decoder::default();
        let mut got = Vec::new();
        for chunk in bytes.chunks(7) {
            d.push(chunk);
            while let Some(m) = d.next_message() {
                got.push(m.unwrap());
            }
        }
        assert_eq!(got, vec![a, b]);
        assert!(d.next_message().is_none());
    }

    #[test]
    fn uris_round_trip() {
        let p = Path::new("/home/me/my project/ä.rs");
        let uri = path_to_uri(p);
        assert_eq!(uri, "file:///home/me/my%20project/%C3%A4.rs");
        assert_eq!(uri_to_path(&uri).unwrap(), p);
        assert_eq!(uri_to_path("http://x"), None);
    }

    #[test]
    fn initialize_handshake_and_server_requests() {
        let mut c = LspClient::new(Language::Rust, Path::new("/p"));
        let init = c.initialize(42);
        assert_eq!(init["method"], "initialize");
        assert_eq!(
            init["params"]["capabilities"]["general"]["positionEncodings"][0],
            "utf-8"
        );
        let id = init["id"].clone();
        let ev = c.handle(json!({"jsonrpc": "2.0", "id": id,
            "result": {"capabilities": {"positionEncoding": "utf-8"}}}));
        assert_eq!(c.state, ServerState::Ready);
        assert_eq!(c.unit, ColumnUnit::Utf8);
        assert!(matches!(&ev[0], LspEvent::Send(m) if m["method"] == "initialized"));
        assert_eq!(ev[1], LspEvent::Ready);

        let ev = c.handle(
            json!({"jsonrpc": "2.0", "id": 7, "method": "workspace/configuration",
            "params": {"items": [{}, {}]}}),
        );
        assert_eq!(
            ev,
            vec![LspEvent::Send(
                json!({"jsonrpc": "2.0", "id": 7, "result": [null, null]})
            )]
        );
    }

    #[test]
    fn document_sync_versions() {
        let mut c = LspClient::new(Language::Rust, Path::new("/p"));
        let path = Path::new("/p/src/main.rs");
        let open = c.did_open(path, "fn main() {}", 0);
        assert_eq!(open["params"]["textDocument"]["languageId"], "rust");
        assert!(c.is_open(path));
        let change = c.did_change(path, "fn main() { }", 3).unwrap();
        assert_eq!(change["params"]["textDocument"]["version"], 2);
        assert_eq!(c.synced_version(path), Some(3));
        assert!(c.did_save(path).is_some());
        assert!(c.did_close(path).is_some());
        assert!(c.did_change(path, "", 4).is_none());
    }

    #[test]
    fn publish_diagnostics_and_progress() {
        let mut c = LspClient::new(Language::Rust, Path::new("/p"));
        c.unit = ColumnUnit::Utf8;
        let ev = c.handle(json!({"jsonrpc": "2.0", "method": "textDocument/publishDiagnostics",
            "params": {"uri": "file:///p/src/main.rs", "diagnostics": [
                {"range": {"start": {"line": 2, "character": 8}, "end": {"line": 2, "character": 11}},
                 "severity": 1, "code": "E0425", "source": "rustc",
                 "message": "cannot find value `x`\nnote: long"},
                {"range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 1}},
                 "severity": 2, "message": "unused"}
            ]}}));
        let LspEvent::Diagnostics { path, items } = &ev[0] else {
            panic!("{ev:?}")
        };
        assert_eq!(path, Path::new("/p/src/main.rs"));
        assert_eq!(items[0].severity, Severity::Error);
        assert_eq!(items[0].message, "cannot find value `x`");
        assert_eq!(items[0].code.as_deref(), Some("E0425"));
        assert_eq!((items[0].line, items[0].col), (2, 8));
        assert_eq!(items[1].severity, Severity::Warning);

        let begin = json!({"jsonrpc": "2.0", "method": "$/progress", "params": {"token": "rustAnalyzer/Indexing",
            "value": {"kind": "begin", "title": "Indexing", "percentage": 0}}});
        assert_eq!(c.handle(begin), vec![LspEvent::Status("Indexing".into())]);
        let report = json!({"jsonrpc": "2.0", "method": "$/progress", "params": {"token": "rustAnalyzer/Indexing",
            "value": {"kind": "report", "message": "3/10 (core)"}}});
        assert_eq!(
            c.handle(report),
            vec![LspEvent::Status("Indexing 3/10 (core)".into())]
        );
        let end = json!({"jsonrpc": "2.0", "method": "$/progress", "params": {"token": "rustAnalyzer/Indexing",
            "value": {"kind": "end"}}});
        assert_eq!(c.handle(end), vec![LspEvent::Status(String::new())]);
    }

    #[test]
    fn column_units() {
        let line = "a→b😀c";
        assert_eq!(char_col(line, 4, ColumnUnit::Utf8), 2); // after "a→"
        assert_eq!(char_col(line, 2, ColumnUnit::Utf16), 2);
        assert_eq!(char_col(line, 5, ColumnUnit::Utf16), 4); // after 😀 (2 units)
        assert_eq!(char_col(line, 99, ColumnUnit::Utf8), 5);
    }
}
