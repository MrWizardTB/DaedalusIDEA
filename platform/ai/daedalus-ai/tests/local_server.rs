//! End to end through the real `curl`: a stand-in model server on
//! 127.0.0.1 answers like Ollama or an OpenAI-compatible server.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use daedalus_ai::runtime::{Cancel, Client, CurlTransport};
use daedalus_ai::{AiBackend, AiConfig, AiError, Message, Role};

fn have_curl() -> bool {
    daedalus_services::lsp::which("curl").is_some()
}

/// The request line, the body, and where to answer.
struct Request {
    path: String,
    body: String,
    stream: TcpStream,
}

fn read_request(stream: TcpStream) -> Request {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut first = String::new();
    reader.read_line(&mut first).unwrap();
    let path = first.split_whitespace().nth(1).unwrap_or("").to_owned();
    let mut len = 0usize;
    loop {
        let mut h = String::new();
        reader.read_line(&mut h).unwrap();
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':')
            && k.eq_ignore_ascii_case("content-length")
        {
            len = v.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; len];
    reader.read_exact(&mut body).unwrap();
    Request {
        path,
        body: String::from_utf8(body).unwrap(),
        stream,
    }
}

fn answer(mut stream: TcpStream, status: &str, kind: &str, chunks: &[&str], pause: Duration) {
    let _ = write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nConnection: close\r\n\r\n"
    );
    for c in chunks {
        let _ = stream.write_all(c.as_bytes());
        let _ = stream.flush();
        thread::sleep(pause);
    }
}

/// A server that answers `n` requests with `handler`; requests are sent
/// back on the channel.
fn serve(
    n: usize,
    handler: impl Fn(Request) -> String + Send + 'static,
) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for s in listener.incoming().take(n) {
            let req = read_request(s.unwrap());
            let _ = tx.send(handler(req));
        }
    });
    (format!("http://127.0.0.1:{port}"), rx)
}

fn cfg(endpoint: &str, backend: AiBackend, model: &str) -> AiConfig {
    AiConfig {
        enabled: true,
        backend,
        endpoint: endpoint.into(),
        model: model.into(),
        timeout_s: 20,
        ..AiConfig::default()
    }
}

fn ask(text: &str) -> Vec<Message> {
    vec![Message {
        role: Role::User,
        content: text.into(),
    }]
}

#[test]
fn ollama_lists_models_and_streams_an_answer() {
    if !have_curl() {
        eprintln!("skipped: no curl");
        return;
    }
    let (ep, seen) = serve(2, |req| {
        let log = format!("{} {}", req.path, req.body);
        match req.path.as_str() {
            "/api/tags" => answer(
                req.stream,
                "200 OK",
                "application/json",
                &[r#"{"models":[{"name":"tiny:1b"}]}"#],
                Duration::ZERO,
            ),
            _ => answer(
                req.stream,
                "200 OK",
                "application/x-ndjson",
                &[
                    "{\"message\":{\"role\":\"assistant\",\"content\":\"Hello \"},\"done\":false}\n",
                    "{\"message\":{\"role\":\"assistant\",\"content\":\"wörld\"},\"done\":false}\n",
                    "{\"message\":{\"role\":\"assistant\",\"content\":\"\"},\"done\":true}\n",
                ],
                Duration::from_millis(20),
            ),
        }
        log
    });
    let c = cfg(&ep, AiBackend::Ollama, "");
    let t = CurlTransport;
    let client = Client::new(&c, &t).unwrap();
    let mut chunks = Vec::new();
    let out = client
        .chat(&ask("explain ünïcode"), &Cancel::new(), &mut |s| {
            chunks.push(s.to_owned())
        })
        .unwrap();
    assert_eq!(out.model, "tiny:1b");
    assert_eq!(out.text, "Hello wörld");
    assert_eq!(chunks.len(), 2);
    assert!(seen.recv().unwrap().starts_with("/api/tags"));
    let chat = seen.recv().unwrap();
    assert!(chat.starts_with("/api/chat "), "{chat}");
    assert!(chat.contains("explain ünïcode"), "body went through stdin");
    assert!(chat.contains("\"model\":\"tiny:1b\""));
}

#[test]
fn openai_compatible_server_streams_sse() {
    if !have_curl() {
        return;
    }
    let (ep, _seen) = serve(1, |req| {
        answer(
            req.stream,
            "200 OK",
            "text/event-stream",
            &[
                "data: {\"choices\":[{\"delta\":{\"content\":\"4\"}}]}\n\n",
                "data: {\"choices\":[{\"delta\":{\"content\":\"2\"}}]}\n\n",
                "data: [DONE]\n\n",
            ],
            Duration::from_millis(10),
        );
        String::new()
    });
    let c = cfg(&ep, AiBackend::OpenAiCompatibleLocal, "local");
    let t = CurlTransport;
    let out = Client::new(&c, &t)
        .unwrap()
        .chat(&ask("6*7"), &Cancel::new(), &mut |_| {})
        .unwrap();
    assert_eq!(out.text, "42");
}

#[test]
fn a_missing_model_is_reported_by_name() {
    if !have_curl() {
        return;
    }
    let (ep, _seen) = serve(1, |req| {
        answer(
            req.stream,
            "404 Not Found",
            "application/json",
            &["{\"error\":\"model \\\"nope:7b\\\" not found, try pulling it first\"}"],
            Duration::ZERO,
        );
        String::new()
    });
    let c = cfg(&ep, AiBackend::Ollama, "nope:7b");
    let t = CurlTransport;
    let e = Client::new(&c, &t)
        .unwrap()
        .chat(&ask("x"), &Cancel::new(), &mut |_| {})
        .unwrap_err();
    assert_eq!(e, AiError::ModelNotFound("nope:7b".into()));
}

#[test]
fn no_server_is_reported_with_the_address() {
    if !have_curl() {
        return;
    }
    // A port that was free a moment ago.
    let port = {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        l.local_addr().unwrap().port()
    };
    let c = cfg(&format!("http://127.0.0.1:{port}"), AiBackend::Ollama, "m");
    let t = CurlTransport;
    let e = Client::new(&c, &t)
        .unwrap()
        .chat(&ask("x"), &Cancel::new(), &mut |_| {})
        .unwrap_err();
    assert_eq!(e, AiError::NoServer(format!("http://127.0.0.1:{port}")));
    assert!(
        e.to_string()
            .starts_with("No local model server at http://127.0.0.1:")
    );
}

#[test]
fn cancel_kills_the_request_promptly() {
    if !have_curl() {
        return;
    }
    let (ep, _seen) = serve(1, |req| {
        answer(
            req.stream,
            "200 OK",
            "application/x-ndjson",
            &[
                "{\"message\":{\"content\":\"first\"},\"done\":false}\n",
                "{\"message\":{\"content\":\"never\"},\"done\":false}\n",
            ],
            Duration::from_secs(15),
        );
        String::new()
    });
    let c = cfg(&ep, AiBackend::Ollama, "m");
    let cancel = Cancel::new();
    let canceller = cancel.clone();
    let started = Instant::now();
    let t = CurlTransport;
    let client = Client::new(&c, &t).unwrap();
    let mut got = String::new();
    let r = client.chat(&ask("x"), &cancel, &mut |s| {
        got.push_str(s);
        // Cancel from another thread, as the IDE does.
        let k = canceller.clone();
        thread::spawn(move || k.cancel());
    });
    assert_eq!(r.unwrap_err(), AiError::Cancelled);
    assert_eq!(got, "first");
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
}
