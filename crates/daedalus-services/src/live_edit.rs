//! Live Edit: a small server on 127.0.0.1 that shows the editor's text in
//! the browser as it is typed, before it is saved. It is started by a
//! Live Edit run configuration ([`crate::run::RunKind::LiveEdit`]) and lives
//! exactly as long as that run: nothing is loaded before Run.
//!
//! Two modes:
//! - **Serve** a folder (a page's web root). Unsaved editor text pushed
//!   with [`LiveEditServer::set_unsaved`] is served instead of the file on
//!   disk until it is saved or the tab closes.
//! - **Proxy** an existing dev server (PHP, Vite, …) on loopback: requests
//!   are passed through, HTML answers get the Live Edit script, WebSocket
//!   upgrades are tunnelled (so the dev server's own hot reload still
//!   works), and unsaved static files (CSS, JS, HTML) under the document
//!   root are answered from the editor.
//!
//! HTML responses get a tiny script that polls [`LIVE_PATH`] for
//! `"<version> <reload>"`: when only stylesheets changed since the page
//! loaded, it swaps them in place (the page keeps its scroll and state);
//! otherwise it reloads. A watcher polls modification times under the root
//! so saves and new files count too.
//!
//! Only `std`. Safety: it binds the loopback address only, accepts only
//! loopback peers, answers only a `localhost`/`127.0.0.1` Host (no DNS
//! rebinding) on every request (proxied ones included), serves regular
//! files whose canonical path stays under the root (no `..`, no symlink
//! escape), proxies only to an `http://` address on loopback, and never
//! runs anything from the project.

use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, PoisonError, RwLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

/// Folders the watcher skips: big, generated, or not served pages.
const SKIP: &[&str] = &[
    "node_modules",
    ".git",
    "target",
    ".daedalus",
    "vendor",
    ".venv",
];
/// Watcher bounds, so a huge tree cannot stall it.
const WATCH_MAX_FILES: usize = 20_000;
const WATCH_EVERY: Duration = Duration::from_millis(400);
/// How often the server threads look at the stop flag while idle.
const STOP_POLL: Duration = Duration::from_millis(40);
/// Largest file served or HTML page rewritten (bigger ones get 413 / 502).
const MAX_FILE: u64 = 64 * 1024 * 1024;
/// The version endpoint polled by the injected script.
pub const LIVE_PATH: &str = "/__daedalus/live-edit";

/// The dev server a Live Edit run proxies: an `http://` address on loopback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Upstream {
    /// `localhost`, `127.0.0.1`, `::1`, … (IPv6 without brackets).
    pub host: String,
    pub port: u16,
    /// The path the URL named (`/` when none): the page opened first.
    pub path: String,
}

impl Upstream {
    /// Parse `http://127.0.0.1:8000/app`.
    ///
    /// # Errors
    ///
    /// Not `http://`, a bad port, or a host that is not this computer.
    pub fn parse(url: &str) -> Result<Self, String> {
        let url = url.trim();
        let rest = match url.split_once("://") {
            Some((scheme, rest)) if scheme.eq_ignore_ascii_case("http") => rest,
            Some((scheme, _)) => {
                return Err(format!(
                    "Proxy URL: use the dev server's http:// address, not {scheme}://"
                ));
            }
            None => return Err("Proxy URL: enter an address such as http://127.0.0.1:8000".into()),
        };
        let (auth, path) = match rest.find(['/', '?', '#']) {
            Some(i) => (&rest[..i], &rest[i..]),
            None => (rest, "/"),
        };
        let path = if path.starts_with('/') {
            path.to_owned()
        } else {
            format!("/{path}")
        };
        let (host, port) = if let Some(v6) = auth.strip_prefix('[') {
            let (h, after) = v6
                .split_once(']')
                .ok_or("Proxy URL: unclosed [ in the address")?;
            (h, after.strip_prefix(':'))
        } else {
            match auth.rsplit_once(':') {
                Some((h, p)) => (h, Some(p)),
                None => (auth, None),
            }
        };
        let port = match port {
            None => 80,
            Some(p) => p
                .parse::<u16>()
                .ok()
                .filter(|p| *p != 0)
                .ok_or_else(|| format!("Proxy URL: “{p}” is not a port"))?,
        };
        let host = host.to_ascii_lowercase();
        if host.is_empty() {
            return Err("Proxy URL: the address has no host".into());
        }
        let local = host == "localhost"
            || host.ends_with(".localhost")
            || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback());
        if !local {
            return Err(format!(
                "Proxy URL: {host} is not this computer; Live Edit proxies a dev server on localhost / 127.0.0.1"
            ));
        }
        Ok(Self { host, port, path })
    }

    /// `host:port` for the Host header (IPv6 in brackets).
    pub fn authority(&self) -> String {
        if self.host.contains(':') {
            format!("[{}]:{}", self.host, self.port)
        } else {
            format!("{}:{}", self.host, self.port)
        }
    }

    pub fn origin(&self) -> String {
        format!("http://{}", self.authority())
    }

    fn connect(&self) -> io::Result<TcpStream> {
        let mut last = io::Error::other(format!("{} has no address", self.host));
        for addr in (self.host.as_str(), self.port).to_socket_addrs()? {
            match TcpStream::connect_timeout(&addr, Duration::from_secs(5)) {
                Ok(s) => return Ok(s),
                Err(e) => last = e,
            }
        }
        Err(last)
    }
}

/// What a Live Edit run starts: made from a configuration by
/// [`crate::run::RunConfig::live_launch_with`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LiveLaunch {
    /// The configuration's name (Run console title).
    pub name: String,
    /// Serve: the folder served. Proxy: the dev server's document root,
    /// watched for saves and used for unsaved static files.
    pub root: PathBuf,
    /// Serve: the page to open (`None`: the root).
    pub open: Option<PathBuf>,
    /// Proxy mode: the dev server.
    pub proxy: Option<Upstream>,
    /// 0: any free port.
    pub port: u16,
    pub open_browser: bool,
}

impl LiveLaunch {
    /// One line for the configuration dialog and the Run console.
    pub fn describe(&self) -> String {
        let port = match self.port {
            0 => "127.0.0.1 (any free port)".to_owned(),
            p => format!("127.0.0.1:{p}"),
        };
        match &self.proxy {
            Some(up) => format!(
                "Proxy {} on {port}, watching {}",
                up.origin(),
                self.root.display()
            ),
            None => format!(
                "Serve {} on {port}{}",
                self.root.display(),
                self.open
                    .as_ref()
                    .and_then(|o| o.strip_prefix(&self.root).ok())
                    .map(|o| format!(", open /{}", o.to_string_lossy()))
                    .unwrap_or_default()
            ),
        }
    }
}

/// State shared by the server threads and the app.
#[derive(Debug)]
struct Shared {
    /// Bumped on every change the browser should see.
    version: AtomicU64,
    /// The last version whose change needs a full reload (not CSS only).
    reload_at: AtomicU64,
    /// Unsaved editor text by canonical path, served instead of the file.
    overlay: RwLock<HashMap<PathBuf, Arc<str>>>,
}

impl Shared {
    fn new() -> Self {
        Self {
            version: AtomicU64::new(1),
            reload_at: AtomicU64::new(1),
            overlay: RwLock::new(HashMap::new()),
        }
    }

    /// Record a change; `css_only` changes are swapped in place.
    fn bump(&self, css_only: bool) {
        let v = self.version.fetch_add(1, Ordering::AcqRel) + 1;
        if !css_only {
            self.reload_at.fetch_max(v, Ordering::AcqRel);
        }
    }

    fn version(&self) -> u64 {
        self.version.load(Ordering::Acquire)
    }

    /// The overlay text for a canonical path, if the editor has one.
    fn unsaved(&self, file: &Path) -> Option<Arc<str>> {
        self.overlay
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(file)
            .cloned()
    }
}

fn is_css(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("css"))
}

/// Files a proxied dev server serves as they are, so the editor's unsaved
/// text can stand in for them (a PHP template must be rendered: it shows
/// once saved).
fn is_static_text(path: &Path) -> bool {
    path.extension().is_some_and(|e| {
        matches!(
            e.to_string_lossy().to_ascii_lowercase().as_str(),
            "css" | "html" | "htm" | "js" | "mjs"
        )
    })
}

/// Everything one request needs.
struct Ctx {
    root: PathBuf,
    port: u16,
    proxy: Option<Upstream>,
    stop: Arc<AtomicBool>,
    shared: Arc<Shared>,
}

/// A running server. [`LiveEditServer::stop`] (or dropping it) stops it and
/// waits for its threads, so the port is free again when it returns.
pub struct LiveEditServer {
    ctx: Arc<Ctx>,
    threads: Vec<JoinHandle<()>>,
}

impl LiveEditServer {
    /// Serve `root` (a folder), or proxy `proxy` with `root` as its
    /// document root, on 127.0.0.1:`port` (0: any free port).
    ///
    /// # Errors
    ///
    /// `root` is not a folder, the port is taken, or the proxy points at
    /// this server's own port.
    pub fn start(root: &Path, port: u16, proxy: Option<Upstream>) -> io::Result<Self> {
        let root = root.canonicalize()?;
        if !root.is_dir() {
            return Err(io::Error::other(format!(
                "{} is not a folder",
                root.display()
            )));
        }
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port)).map_err(|e| {
            if e.kind() == io::ErrorKind::AddrInUse {
                io::Error::other(format!("port {port} on 127.0.0.1 is already in use"))
            } else {
                e
            }
        })?;
        let port = listener.local_addr()?.port();
        if proxy.as_ref().is_some_and(|up| up.port == port) {
            return Err(io::Error::other(format!(
                "the proxy URL points at Live Edit's own port {port}"
            )));
        }
        listener.set_nonblocking(true)?;
        let ctx = Arc::new(Ctx {
            root,
            port,
            proxy,
            stop: Arc::new(AtomicBool::new(false)),
            shared: Arc::new(Shared::new()),
        });
        let mut threads = Vec::with_capacity(2);
        let watch_ctx = ctx.clone();
        threads.push(
            std::thread::Builder::new()
                .name("daedalus-live-watch".into())
                .spawn(move || watch(&watch_ctx))?,
        );
        let accept_ctx = ctx.clone();
        let accepting = std::thread::Builder::new()
            .name("daedalus-live".into())
            .spawn(move || accept(&listener, &accept_ctx));
        match accepting {
            Ok(t) => threads.push(t),
            Err(e) => {
                ctx.stop.store(true, Ordering::Relaxed);
                for t in threads {
                    let _ = t.join();
                }
                return Err(e);
            }
        }
        Ok(Self { ctx, threads })
    }

    /// Stop serving and wait until the port is released.
    pub fn stop(&mut self) {
        self.ctx.stop.store(true, Ordering::Relaxed);
        for t in self.threads.drain(..) {
            let _ = t.join();
        }
    }

    /// Show `text` (the editor's unsaved contents) for `file` instead of
    /// what is on disk; `None` goes back to the file (saved or closed).
    /// Files outside the root are ignored, and so are files a proxied dev
    /// server must render itself. Returns whether the browser was told.
    pub fn set_unsaved(&self, file: &Path, text: Option<&str>) -> bool {
        let Ok(file) = file.canonicalize() else {
            return false;
        };
        if !file.starts_with(&self.ctx.root) || (self.ctx.proxy.is_some() && !is_static_text(&file))
        {
            return false;
        }
        let shared = &self.ctx.shared;
        let mut overlay = shared
            .overlay
            .write()
            .unwrap_or_else(PoisonError::into_inner);
        let changed = match text {
            Some(t) if overlay.get(&file).is_some_and(|old| &**old == t) => false,
            Some(t) => {
                overlay.insert(file.clone(), Arc::from(t));
                true
            }
            None => overlay.remove(&file).is_some(),
        };
        drop(overlay);
        if changed {
            shared.bump(is_css(&file));
        }
        changed
    }

    pub fn root(&self) -> &Path {
        &self.ctx.root
    }

    pub fn port(&self) -> u16 {
        self.ctx.port
    }

    /// The browser URL for `file` (or the root for a folder / `None`), if
    /// it is under the root. Proxy mode: the dev server URL's path.
    pub fn url_for(&self, file: Option<&Path>) -> Option<String> {
        if let Some(up) = &self.ctx.proxy {
            return Some(format!("http://127.0.0.1:{}{}", self.ctx.port, up.path));
        }
        let base = format!("http://127.0.0.1:{}/", self.ctx.port);
        let Some(file) = file else {
            return Some(base);
        };
        let file = file.canonicalize().ok()?;
        let rel = file.strip_prefix(&self.ctx.root).ok()?;
        let mut url = base;
        let parts: Vec<String> = rel
            .components()
            .filter_map(|c| match c {
                Component::Normal(s) => Some(encode(&s.to_string_lossy())),
                _ => None,
            })
            .collect();
        url.push_str(&parts.join("/"));
        if file.is_dir() && !url.ends_with('/') {
            url.push('/');
        }
        Some(url)
    }
}

impl Drop for LiveEditServer {
    fn drop(&mut self) {
        self.stop();
    }
}

/// The folder Live Edit serves for a project, and the page it opens: the
/// project root when it has `index.html`, else the first of `public/`,
/// `src/`, `www/`, `docs/` that has one, else the root (folder listing).
pub fn web_root(project: &Path) -> PathBuf {
    if project.join("index.html").is_file() {
        return project.to_path_buf();
    }
    ["public", "src", "www", "docs"]
        .iter()
        .map(|d| project.join(d))
        .find(|d| d.join("index.html").is_file())
        .unwrap_or_else(|| project.to_path_buf())
}

// ---- threads ----------------------------------------------------------------

/// Accept connections until stopped; the listener is dropped (the port
/// released) when this returns.
fn accept(listener: &TcpListener, ctx: &Arc<Ctx>) {
    while !ctx.stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, peer)) => {
                let ctx = ctx.clone();
                let _ = std::thread::Builder::new()
                    .name("daedalus-live-req".into())
                    .spawn(move || {
                        let _ = serve(stream, peer, &ctx);
                    });
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => std::thread::sleep(STOP_POLL),
            Err(_) => std::thread::sleep(STOP_POLL * 5),
        }
    }
}

/// Bump the version whenever the newest modification time or the file
/// count under the root changes (a save, a new or deleted file). A change
/// that only touched a stylesheet is marked CSS-only.
fn watch(ctx: &Ctx) {
    let mut last = snapshot(&ctx.root);
    let mut next = Instant::now() + WATCH_EVERY;
    while !ctx.stop.load(Ordering::Relaxed) {
        if Instant::now() < next {
            std::thread::sleep(STOP_POLL);
            continue;
        }
        next = Instant::now() + WATCH_EVERY;
        let now = snapshot(&ctx.root);
        if (now.0, now.1) != (last.0, last.1) {
            let css_only = now.1 == last.1 && now.2.as_deref().is_some_and(is_css);
            last = now;
            ctx.shared.bump(css_only);
        }
    }
}

/// Newest modification time, file count, and the newest file.
fn snapshot(root: &Path) -> (SystemTime, usize, Option<PathBuf>) {
    let mut newest = SystemTime::UNIX_EPOCH;
    let mut newest_file = None;
    let mut count = 0usize;
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for e in entries.flatten() {
            if count >= WATCH_MAX_FILES {
                return (newest, count, newest_file);
            }
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() {
                continue;
            }
            if ft.is_dir() {
                if !SKIP.iter().any(|s| e.file_name() == *s) {
                    stack.push(e.path());
                }
                continue;
            }
            count += 1;
            if let Ok(m) = e.metadata().and_then(|m| m.modified())
                && m > newest
            {
                newest = m;
                newest_file = Some(e.path());
            }
        }
    }
    (newest, count, newest_file)
}

// ---- one request -------------------------------------------------------------

/// `Name: value` header lines up to the blank line (at most 100).
fn read_headers(reader: &mut impl BufRead) -> io::Result<Vec<(String, String)>> {
    let mut headers = Vec::new();
    for _ in 0..100 {
        let mut line = String::new();
        if reader.by_ref().take(8192).read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':') {
            headers.push((k.trim().to_owned(), v.trim().to_owned()));
        }
    }
    Ok(headers)
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

fn serve(stream: TcpStream, peer: SocketAddr, ctx: &Ctx) -> io::Result<()> {
    if !peer.ip().is_loopback() {
        return Ok(());
    }
    stream.set_nonblocking(false)?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.by_ref().take(8192).read_line(&mut request_line)?;
    let headers = read_headers(&mut reader)?;
    let host = header(&headers, "host").unwrap_or("").to_ascii_lowercase();
    let mut out = stream;
    let mut parts = request_line.split_whitespace();
    let (method, target) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let head = method == "HEAD";
    let port = ctx.port;
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return respond(&mut out, 403, "text/plain", b"Forbidden host", head);
    }
    let path = target.split(['?', '#']).next().unwrap_or("/");
    let shared = &ctx.shared;
    if path == LIVE_PATH {
        let v = format!(
            "{} {}",
            shared.version(),
            shared.reload_at.load(Ordering::Acquire)
        );
        return respond(&mut out, 200, "text/plain", v.as_bytes(), head);
    }
    if let Some(up) = &ctx.proxy {
        // An unsaved static file under the document root: the editor's text.
        if (method == "GET" || head)
            && let Some(file) = resolve(&ctx.root, path)
            && file.is_file()
            && shared.unsaved(&file).is_some()
        {
            return send_file(&mut out, &file, shared, head);
        }
        return proxy(out, reader, method, target, &headers, up, ctx);
    }
    if method != "GET" && !head {
        return respond(&mut out, 405, "text/plain", b"Method not allowed", head);
    }
    let Some(file) = resolve(&ctx.root, path) else {
        return respond(&mut out, 404, "text/plain", b"Not found", head);
    };
    if file.is_dir() {
        // `/dir` -> `/dir/` so relative links in its index resolve.
        if !path.ends_with('/') {
            let loc = format!("{path}/");
            let msg = format!(
                "HTTP/1.1 301 Moved Permanently\r\nLocation: {loc}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            );
            return out.write_all(msg.as_bytes());
        }
        let index = file.join("index.html");
        if index.is_file() {
            return send_file(&mut out, &index, shared, head);
        }
        let page = listing(&ctx.root, &file, shared);
        return respond(
            &mut out,
            200,
            "text/html; charset=utf-8",
            page.as_bytes(),
            head,
        );
    }
    send_file(&mut out, &file, shared, head)
}

// ---- proxy ---------------------------------------------------------------------

/// Pass one request to the dev server and its answer back; HTML gets the
/// Live Edit script, an `Upgrade` (WebSocket) is tunnelled both ways.
fn proxy(
    mut client: TcpStream,
    mut reader: BufReader<TcpStream>,
    method: &str,
    target: &str,
    headers: &[(String, String)],
    up: &Upstream,
    ctx: &Ctx,
) -> io::Result<()> {
    let head = method == "HEAD";
    let upstream = match up.connect() {
        Ok(s) => s,
        Err(e) => {
            let page = format!(
                "<!doctype html><meta charset=utf-8><title>Dev server not reachable</title>\
                 <body style=\"font:14px system-ui;margin:2rem\"><h3>Cannot reach {}</h3>\
                 <p>{}</p><p>Start the dev server; this page reloads when a file changes.</p></body>",
                escape(&up.origin()),
                escape(&e.to_string())
            );
            let page = inject(&page, ctx.shared.version());
            return respond(
                &mut client,
                502,
                "text/html; charset=utf-8",
                page.as_bytes(),
                head,
            );
        }
    };
    if header(headers, "transfer-encoding").is_some() {
        return respond(&mut client, 411, "text/plain", b"Length required", head);
    }
    let length = match header(headers, "content-length").map(str::parse::<u64>) {
        None => 0,
        Some(Ok(n)) if n <= MAX_FILE => n,
        Some(_) => return respond(&mut client, 400, "text/plain", b"Bad Content-Length", head),
    };
    let upgrade = header(headers, "upgrade").is_some();
    let ours = [
        format!("http://127.0.0.1:{}", ctx.port),
        format!("http://localhost:{}", ctx.port),
    ];
    let mut req = format!("{method} {target} HTTP/1.1\r\nHost: {}\r\n", up.authority());
    for (k, v) in headers {
        let lower = k.to_ascii_lowercase();
        let v = match lower.as_str() {
            // Plain bodies only, so HTML can get the script.
            "host" | "accept-encoding" | "proxy-connection" | "keep-alive" | "te" | "trailer" => {
                continue;
            }
            "connection" if !upgrade => continue,
            "origin" | "referer" => rebase(v, &ours, &up.origin()),
            _ => v.clone(),
        };
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if !upgrade {
        req.push_str("Connection: close\r\n");
    }
    req.push_str("\r\n");
    upstream.set_write_timeout(Some(Duration::from_secs(10)))?;
    let mut to_up = upstream.try_clone()?;
    to_up.write_all(req.as_bytes())?;
    if length > 0 {
        io::copy(&mut (&mut reader).take(length), &mut to_up)?;
    }
    if upgrade {
        return tunnel(reader, client, upstream, &ctx.stop);
    }

    upstream.set_read_timeout(Some(Duration::from_secs(60)))?;
    let mut from_up = BufReader::new(upstream);
    let mut status = String::new();
    from_up.by_ref().take(8192).read_line(&mut status)?;
    let code: u16 = status
        .split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(502);
    let rheaders = read_headers(&mut from_up)?;
    let html = header(&rheaders, "content-type")
        .is_some_and(|t| t.trim().to_ascii_lowercase().starts_with("text/html"));
    let no_body = head || code == 204 || code == 304 || (100..200).contains(&code);
    let chunked = header(&rheaders, "transfer-encoding")
        .is_some_and(|t| t.to_ascii_lowercase().contains("chunked"));
    let encoded =
        header(&rheaders, "content-encoding").is_some_and(|e| !e.eq_ignore_ascii_case("identity"));
    let mut out = String::from(status.trim_end());
    out.push_str("\r\n");
    let inject_here = html && !no_body && !encoded;
    for (k, v) in &rheaders {
        let lower = k.to_ascii_lowercase();
        if lower == "connection"
            || lower == "keep-alive"
            || (inject_here && (lower == "content-length" || lower == "transfer-encoding"))
        {
            continue;
        }
        let v = if lower == "location" {
            rebase(v, &[up.origin()], &ours[0])
        } else {
            v.clone()
        };
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    if inject_here {
        let body = if chunked {
            read_chunked(&mut from_up)?
        } else if let Some(n) =
            header(&rheaders, "content-length").and_then(|n| n.parse::<u64>().ok())
        {
            let mut b = Vec::new();
            (&mut from_up).take(n.min(MAX_FILE)).read_to_end(&mut b)?;
            b
        } else {
            let mut b = Vec::new();
            (&mut from_up).take(MAX_FILE).read_to_end(&mut b)?;
            b
        };
        let page = inject(&String::from_utf8_lossy(&body), ctx.shared.version());
        out.push_str(&format!(
            "Content-Length: {}\r\nConnection: close\r\n\r\n",
            page.len()
        ));
        client.write_all(out.as_bytes())?;
        client.write_all(page.as_bytes())?;
        return client.flush();
    }
    out.push_str("Connection: close\r\n\r\n");
    client.write_all(out.as_bytes())?;
    if !no_body {
        // Streamed as it comes (event streams too), until the dev server
        // closes it or Live Edit stops.
        from_up.get_ref().set_read_timeout(Some(STOP_POLL * 25))?;
        pump(&mut from_up, &mut client, &ctx.stop);
    }
    client.flush()
}

/// `value` with a leading `from` origin replaced by `to`.
fn rebase(value: &str, from: &[String], to: &str) -> String {
    from.iter()
        .find_map(|f| value.strip_prefix(f.as_str()))
        .filter(|rest| rest.is_empty() || rest.starts_with(['/', '?', '#']))
        .map_or_else(|| value.to_owned(), |rest| format!("{to}{rest}"))
}

/// A `Transfer-Encoding: chunked` body, decoded (at most [`MAX_FILE`]).
fn read_chunked(r: &mut impl BufRead) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let mut line = String::new();
        r.by_ref().take(1024).read_line(&mut line)?;
        let size = line.trim().split(';').next().unwrap_or("");
        let size = usize::from_str_radix(size.trim(), 16)
            .map_err(|_| io::Error::other("bad chunk size from the dev server"))?;
        if size == 0 {
            // Trailers up to the blank line.
            read_headers(r)?;
            return Ok(out);
        }
        if (out.len() + size) as u64 > MAX_FILE {
            return Err(io::Error::other("page too large"));
        }
        let start = out.len();
        out.resize(start + size, 0);
        r.read_exact(&mut out[start..])?;
        let mut crlf = [0u8; 2];
        r.read_exact(&mut crlf)?;
    }
}

/// Copy `from` to `to` until either side closes or Live Edit stops (reads
/// time out now and then so the stop flag is seen).
fn pump(from: &mut impl Read, to: &mut TcpStream, stop: &AtomicBool) {
    let mut buf = [0u8; 16 * 1024];
    loop {
        match from.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                if to.write_all(&buf[..n]).is_err() {
                    break;
                }
            }
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) =>
            {
                if stop.load(Ordering::Relaxed) {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

/// Both directions of an upgraded connection (WebSocket).
fn tunnel(
    mut client_in: BufReader<TcpStream>,
    client: TcpStream,
    upstream: TcpStream,
    stop: &Arc<AtomicBool>,
) -> io::Result<()> {
    let tick = Some(STOP_POLL * 25);
    client.set_read_timeout(tick)?;
    upstream.set_read_timeout(tick)?;
    let (mut up_in, mut client_out) = (upstream.try_clone()?, client.try_clone()?);
    let back_stop = stop.clone();
    let back = std::thread::Builder::new()
        .name("daedalus-live-ws".into())
        .spawn(move || pump(&mut up_in, &mut client_out, &back_stop))?;
    let mut up_out = upstream.try_clone()?;
    pump(&mut client_in, &mut up_out, stop);
    let _ = upstream.shutdown(std::net::Shutdown::Both);
    let _ = client.shutdown(std::net::Shutdown::Both);
    let _ = back.join();
    Ok(())
}

/// The file under `root` for a URL path, or `None` when it leaves the root,
/// is not a regular file/folder, or is malformed.
pub fn resolve(root: &Path, url_path: &str) -> Option<PathBuf> {
    let decoded = decode(url_path)?;
    let mut p = root.to_path_buf();
    for seg in decoded.split('/').filter(|s| !s.is_empty() && *s != ".") {
        if seg == ".." || seg.contains('\\') || seg.contains('\0') {
            return None;
        }
        p.push(seg);
    }
    let real = p.canonicalize().ok()?;
    if !real.starts_with(root) {
        return None;
    }
    let meta = std::fs::metadata(&real).ok()?;
    (meta.is_file() || meta.is_dir()).then_some(real)
}

fn send_file(out: &mut TcpStream, file: &Path, shared: &Shared, head: bool) -> io::Result<()> {
    let mime = mime_of(file);
    let body: Cow<'_, [u8]> = match shared.unsaved(file) {
        Some(text) => Cow::Owned(text.as_bytes().to_vec()),
        None => {
            if std::fs::metadata(file)?.len() > MAX_FILE {
                return respond(out, 413, "text/plain", b"File too large", head);
            }
            Cow::Owned(std::fs::read(file)?)
        }
    };
    if mime.starts_with("text/html") {
        let html = inject(
            &String::from_utf8_lossy(&body),
            shared.version.load(Ordering::Acquire),
        );
        return respond(out, 200, mime, html.as_bytes(), head);
    }
    respond(out, 200, mime, &body, head)
}

fn respond(out: &mut TcpStream, code: u16, mime: &str, body: &[u8], head: bool) -> io::Result<()> {
    let reason = match code {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        411 => "Length Required",
        413 => "Payload Too Large",
        502 => "Bad Gateway",
        _ => "Error",
    };
    let header = format!(
        "HTTP/1.1 {code} {reason}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",
        body.len()
    );
    out.write_all(header.as_bytes())?;
    if !head {
        out.write_all(body)?;
    }
    out.flush()
}

/// The Live Edit script, before `</body>` (or at the end): reload when a
/// non-CSS change arrived since `version`, else swap same-origin
/// stylesheets (the new `<link>` loads before the old one is removed, so
/// the page does not flash unstyled).
fn inject(html: &str, version: u64) -> String {
    let script = format!(
        "<script>/* Daedalus Live Edit */(()=>{{let v={version};const swap=n=>\
         document.querySelectorAll('link[rel~=\"stylesheet\"]').forEach(l=>{{const u=new URL(l.href);\
         if(u.origin!==location.origin)return;u.searchParams.set('__dle',n);const c=l.cloneNode();\
         c.href=u.href;c.onload=()=>l.remove();l.after(c)}});setInterval(()=>\
         fetch('{LIVE_PATH}',{{cache:'no-store'}}).then(r=>r.text()).then(t=>{{\
         const[n,r]=t.split(' ').map(Number);if(!(n>v))return;if(r>v)location.reload();\
         else{{swap(n);v=n}}}}).catch(()=>{{}}),300)}})();</script>"
    );
    match html.to_ascii_lowercase().rfind("</body>") {
        Some(i) => format!("{}{script}{}", &html[..i], &html[i..]),
        None => format!("{html}{script}"),
    }
}

fn listing(root: &Path, dir: &Path, shared: &Shared) -> String {
    let rel = dir.strip_prefix(root).unwrap_or(Path::new(""));
    let title = format!("/{}", rel.to_string_lossy());
    let mut names: Vec<(bool, String)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| {
            (
                e.path().is_dir(),
                e.file_name().to_string_lossy().into_owned(),
            )
        })
        .filter(|(_, n)| !n.starts_with('.'))
        .collect();
    names.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let mut body = format!(
        "<!doctype html><meta charset=utf-8><title>{t}</title>\
         <style>body{{font:14px system-ui;margin:2rem}}a{{display:block;padding:2px 0}}</style><h3>{t}</h3>",
        t = escape(&title)
    );
    if !rel.as_os_str().is_empty() {
        body.push_str("<a href=\"../\">../</a>");
    }
    for (is_dir, n) in names {
        let slash = if is_dir { "/" } else { "" };
        body.push_str(&format!(
            "<a href=\"{}{slash}\">{}{slash}</a>",
            encode(&n),
            escape(&n)
        ));
    }
    inject(&body, shared.version.load(Ordering::Acquire))
}

fn mime_of(file: &Path) -> &'static str {
    let ext = file
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" | "cjs" => "text/javascript; charset=utf-8",
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "wasm" => "application/wasm",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "pdf" => "application/pdf",
        "xml" => "application/xml",
        "txt" | "md" | "csv" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Percent-decode a URL path; `None` for bad escapes or non-UTF-8.
fn decode(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = std::str::from_utf8(b.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// Percent-encode one path segment.
fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get(port: u16, path: &str, host: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET {path} HTTP/1.1\r\nHost: {host}\r\n\r\n").unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    #[test]
    fn serves_files_injects_reload_and_stays_in_root() {
        let dir = std::env::temp_dir().join(format!("daedalus-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("site/a b")).unwrap();
        std::fs::write(dir.join("site/index.html"), "<html><body>hi</body></html>").unwrap();
        std::fs::write(dir.join("site/a b/x.css"), "p{}").unwrap();
        std::fs::write(dir.join("secret.txt"), "no").unwrap();
        let srv = LiveEditServer::start(&dir.join("site"), 0, None).unwrap();
        let port = srv.port();
        let host = format!("127.0.0.1:{port}");

        let page = get(port, "/", &host);
        assert!(page.starts_with("HTTP/1.1 200"), "{page}");
        assert!(page.contains("hi") && page.contains(LIVE_PATH));
        assert!(page.find(LIVE_PATH).unwrap() < page.find("</body>").unwrap());
        assert!(get(port, "/a%20b/x.css", &host).contains("text/css"));
        assert!(get(port, "/../secret.txt", &host).starts_with("HTTP/1.1 404"));
        assert!(get(port, "/a%20b/..%2F..%2Fsecret.txt", &host).starts_with("HTTP/1.1 404"));
        assert!(get(port, "/", "evil.example:80").starts_with("HTTP/1.1 403"));
        assert!(get(port, "/a%20b", &host).starts_with("HTTP/1.1 301"));

        let v1 = get(port, LIVE_PATH, &host);
        std::thread::sleep(Duration::from_millis(1100));
        std::fs::write(dir.join("site/new.js"), "1").unwrap();
        std::thread::sleep(Duration::from_millis(1100));
        let v2 = get(port, LIVE_PATH, &host);
        assert_ne!(v1.rsplit("\r\n\r\n").next(), v2.rsplit("\r\n\r\n").next());

        assert_eq!(
            srv.url_for(Some(&dir.join("site/a b/x.css"))).unwrap(),
            format!("http://127.0.0.1:{port}/a%20b/x.css")
        );
        assert!(srv.url_for(Some(&dir.join("secret.txt"))).is_none());
        drop(srv);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// `"<version> <reload>"` from the version endpoint.
    fn versions(port: u16) -> (u64, u64) {
        let r = get(port, LIVE_PATH, &format!("127.0.0.1:{port}"));
        let body = r.rsplit("\r\n\r\n").next().unwrap();
        let (v, at) = body.split_once(' ').unwrap();
        (v.parse().unwrap(), at.parse().unwrap())
    }

    #[test]
    fn unsaved_text_is_served_and_css_edits_swap_without_reload() {
        let dir = std::env::temp_dir().join(format!("daedalus-live-edit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), "<body>saved</body>").unwrap();
        std::fs::write(dir.join("site.css"), "p{color:red}").unwrap();
        let srv = LiveEditServer::start(&dir, 0, None).unwrap();
        let port = srv.port();
        let host = format!("127.0.0.1:{port}");

        // CSS typed in the editor: served at once, no reload asked.
        let (v0, r0) = versions(port);
        assert!(srv.set_unsaved(&dir.join("site.css"), Some("p{color:blue}")));
        assert!(!srv.set_unsaved(&dir.join("site.css"), Some("p{color:blue}")));
        assert!(get(port, "/site.css", &host).ends_with("p{color:blue}"));
        let (v1, r1) = versions(port);
        assert!(v1 > v0);
        assert_eq!(r1, r0, "a CSS-only change must not reload");

        // HTML typed in the editor: served with the script, reload asked.
        assert!(srv.set_unsaved(&dir.join("index.html"), Some("<body>typed</body>")));
        let page = get(port, "/", &host);
        assert!(page.contains("typed") && page.contains("Daedalus Live Edit"));
        let (v2, r2) = versions(port);
        assert!(v2 > v1 && r2 == v2);

        // Saved or closed: back to the disk.
        assert!(srv.set_unsaved(&dir.join("site.css"), None));
        assert!(get(port, "/site.css", &host).ends_with("p{color:red}"));
        assert!(!srv.set_unsaved(&std::env::temp_dir().join("elsewhere.css"), Some("x")));
        drop(srv);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn web_root_prefers_an_index() {
        let dir = std::env::temp_dir().join(format!("daedalus-live-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("public")).unwrap();
        assert_eq!(web_root(&dir), dir);
        std::fs::write(dir.join("public/index.html"), "").unwrap();
        assert_eq!(web_root(&dir), dir.join("public"));
        std::fs::write(dir.join("index.html"), "").unwrap();
        assert_eq!(web_root(&dir), dir);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn upstream_must_be_http_on_this_computer() {
        let up = Upstream::parse("http://127.0.0.1:8000").unwrap();
        assert_eq!(
            (up.host.as_str(), up.port, up.path.as_str()),
            ("127.0.0.1", 8000, "/")
        );
        let up = Upstream::parse(" http://LOCALHOST:5173/app?x=1 ").unwrap();
        assert_eq!(
            (up.host.as_str(), up.path.as_str()),
            ("localhost", "/app?x=1")
        );
        let up = Upstream::parse("http://[::1]:3000/").unwrap();
        assert_eq!(up.authority(), "[::1]:3000");
        assert_eq!(Upstream::parse("http://127.0.0.1").unwrap().port, 80);
        for bad in [
            "https://127.0.0.1:8000",
            "http://example.com:80",
            "http://10.0.0.5:8000",
            "http://127.0.0.1:0",
            "http://127.0.0.1:http",
            "127.0.0.1:8000",
            "http://:8000",
        ] {
            assert!(Upstream::parse(bad).is_err(), "{bad} should be refused");
        }
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("daedalus-live-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A free port on 127.0.0.1 (bound, then released).
    fn free_port() -> u16 {
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .unwrap()
            .local_addr()
            .unwrap()
            .port()
    }

    #[test]
    fn stop_releases_a_fixed_port_at_once() {
        let dir = temp("port");
        let port = free_port();
        let mut srv = LiveEditServer::start(&dir, port, None).unwrap();
        assert_eq!(srv.port(), port);
        let busy = LiveEditServer::start(&dir, port, None).err().unwrap();
        assert!(busy.to_string().contains("in use"), "{busy}");
        srv.stop();
        // Restart (Stop then Run, or "Single instance" restart) on the same port.
        let again = LiveEditServer::start(&dir, port, None).unwrap();
        assert!(get(port, "/", &format!("127.0.0.1:{port}")).starts_with("HTTP/1.1 200"));
        drop(again);
        assert!(TcpStream::connect(("127.0.0.1", port)).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Raw request, whole answer.
    fn send(port: u16, request: &str) -> String {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(request.as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    }

    /// A dev server stand-in: answers by path and reports each request
    /// (request line and headers) on the channel.
    /// Each request the fake dev server saw: request line and headers.
    type Seen = std::sync::mpsc::Receiver<(String, Vec<(String, String)>)>;

    fn fake_dev_server() -> (u16, Seen) {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                let headers = read_headers(&mut reader).unwrap();
                let path = line.split_whitespace().nth(1).unwrap_or("").to_owned();
                let _ = tx.send((line.trim().to_owned(), headers));
                let html = "<html><body>from dev server</body></html>";
                let answer = match path.as_str() {
                    "/" => {
                        let (a, b) = html.split_at(10);
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n{:x}\r\n{a}\r\n{:x}\r\n{b}\r\n0\r\n\r\n",
                            a.len(),
                            b.len()
                        )
                    }
                    "/style.css" => {
                        "HTTP/1.1 200 OK\r\nContent-Type: text/css\r\nContent-Length: 3\r\n\r\np{}"
                            .into()
                    }
                    "/empty" => "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n".into(),
                    "/redir" => format!(
                        "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:{port}/style.css\r\nContent-Length: 0\r\n\r\n"
                    ),
                    _ => format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\n\r\n{}",
                        html.len(),
                        if line.starts_with("HEAD") { "" } else { html }
                    ),
                };
                let mut s = stream;
                let _ = s.write_all(answer.as_bytes());
            }
        });
        (port, rx)
    }

    fn body(answer: &str) -> &str {
        answer.split_once("\r\n\r\n").map_or("", |(_, b)| b)
    }

    #[test]
    fn proxy_injects_html_and_keeps_its_rules() {
        let dir = temp("proxy");
        std::fs::write(dir.join("style.css"), "p{}").unwrap();
        std::fs::write(dir.join("page.php"), "<?php").unwrap();
        let (up_port, seen) = fake_dev_server();
        let up = Upstream::parse(&format!("http://127.0.0.1:{up_port}/")).unwrap();
        let srv = LiveEditServer::start(&dir, 0, Some(up)).unwrap();
        let port = srv.port();
        let host = format!("127.0.0.1:{port}");
        assert_eq!(srv.url_for(None).unwrap(), format!("http://{host}/"));

        // Chunked HTML: decoded, script injected, Content-Length recomputed.
        let page = send(
            port,
            &format!(
                "GET / HTTP/1.1\r\nHost: {host}\r\nAccept-Encoding: gzip, br\r\nOrigin: http://{host}\r\n\r\n"
            ),
        );
        assert!(page.starts_with("HTTP/1.1 200"), "{page}");
        let b = body(&page);
        assert!(b.contains("from dev server") && b.find(LIVE_PATH) < b.find("</body>"));
        assert!(page.contains(&format!("Content-Length: {}\r\n", b.len())));
        assert!(!page.to_ascii_lowercase().contains("transfer-encoding"));
        let (line, headers) = seen.recv().unwrap();
        assert_eq!(line, "GET / HTTP/1.1");
        assert_eq!(
            header(&headers, "host"),
            Some(format!("127.0.0.1:{up_port}").as_str())
        );
        assert_eq!(header(&headers, "accept-encoding"), None);
        assert_eq!(header(&headers, "connection"), Some("close"));
        assert_eq!(
            header(&headers, "origin"),
            Some(format!("http://127.0.0.1:{up_port}").as_str())
        );

        // Static files pass through until the editor has unsaved text.
        assert_eq!(body(&get(port, "/style.css", &host)), "p{}");
        assert!(seen.recv().is_ok());
        assert!(srv.set_unsaved(&dir.join("style.css"), Some("p{color:blue}")));
        assert_eq!(body(&get(port, "/style.css", &host)), "p{color:blue}");
        // A template must be rendered by the dev server: not overlaid.
        assert!(!srv.set_unsaved(&dir.join("page.php"), Some("<?php echo 1;")));

        // No body for 204 and HEAD; redirects come back to Live Edit.
        let empty = get(port, "/empty", &host);
        assert!(
            empty.starts_with("HTTP/1.1 204") && body(&empty).is_empty(),
            "{empty}"
        );
        let head = send(port, &format!("HEAD /len HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(
            head.starts_with("HTTP/1.1 200") && body(&head).is_empty(),
            "{head}"
        );
        let redir = get(port, "/redir", &host);
        assert!(
            redir.contains(&format!("Location: http://{host}/style.css")),
            "{redir}"
        );
        while seen.try_recv().is_ok() {}

        // The Host rule holds for proxied and upgrade requests: the dev
        // server never sees them.
        assert!(get(port, "/", "evil.example").starts_with("HTTP/1.1 403"));
        let ws = send(
            port,
            "GET /ws HTTP/1.1\r\nHost: evil.example\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n",
        );
        assert!(ws.starts_with("HTTP/1.1 403"));
        std::thread::sleep(Duration::from_millis(100));
        assert!(seen.try_recv().is_err());
        drop(srv);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn proxy_refuses_its_own_port_and_reports_a_missing_dev_server() {
        let dir = temp("proxy-bad");
        let port = free_port();
        let own = Upstream::parse(&format!("http://127.0.0.1:{port}")).unwrap();
        let err = LiveEditServer::start(&dir, port, Some(own)).err().unwrap();
        assert!(err.to_string().contains("own port"), "{err}");

        let gone = Upstream::parse(&format!("http://127.0.0.1:{}", free_port())).unwrap();
        let srv = LiveEditServer::start(&dir, 0, Some(gone)).unwrap();
        let page = get(srv.port(), "/", &format!("127.0.0.1:{}", srv.port()));
        assert!(
            page.starts_with("HTTP/1.1 502") && page.contains(LIVE_PATH),
            "{page}"
        );
        drop(srv);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
