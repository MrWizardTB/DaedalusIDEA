//! `daedalus-ai-eval`: run the eval prompts against the local model.
//!
//! ```text
//! daedalus-ai-eval [--enable] [--backend ollama|llamacpp|openai-compatible-local]
//!                  [--endpoint URL] [--model NAME] [--timeout S] [--check-only]
//!                  [FILE.jsonl ...]
//! ```
//!
//! Settings come from the IDE's `[ai]` section; flags override them. AI is
//! off by default: pass `--enable` (or turn it on in Settings › AI) to
//! allow requests. Only a local endpoint is accepted. Without files, every
//! `ai/datasets-evals/*.jsonl` under the current directory is used.
//! `--check-only` parses the datasets and contacts nothing.

use std::path::PathBuf;
use std::process::ExitCode;

use daedalus_ai::evals;
use daedalus_ai::runtime::{Cancel, Client, CurlTransport};
use daedalus_ai::{AiBackend, AiConfig};

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("daedalus-ai-eval: {e}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode, String> {
    let mut cfg = daedalus_services::config::config_path()
        .and_then(|p| daedalus_services::config::Config::load_lenient(&p).ok())
        .map(|(c, _)| c.ai)
        .unwrap_or_default();
    let mut files: Vec<PathBuf> = Vec::new();
    let mut check_only = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("{name} needs a value"));
        match a.as_str() {
            "--enable" => cfg.enabled = true,
            "--check-only" => check_only = true,
            "--backend" => {
                let v = value("--backend")?;
                cfg.backend = AiBackend::from_id(&v).ok_or(format!("unknown backend {v}"))?;
            }
            "--endpoint" => cfg.endpoint = value("--endpoint")?,
            "--model" => cfg.model = value("--model")?,
            "--timeout" => {
                cfg.timeout_s = value("--timeout")?
                    .parse()
                    .map_err(|_| "--timeout takes seconds".to_string())?
            }
            "-h" | "--help" => {
                println!(
                    "usage: daedalus-ai-eval [--enable] [--backend B] [--endpoint URL] \
                     [--model NAME] [--timeout S] [--check-only] [FILE.jsonl ...]"
                );
                return Ok(ExitCode::SUCCESS);
            }
            f if !f.starts_with('-') => files.push(f.into()),
            other => return Err(format!("unknown option {other}")),
        }
    }
    if files.is_empty() {
        let dir = PathBuf::from("ai/datasets-evals");
        let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map_err(|e| format!("{}: {e} (pass .jsonl files)", dir.display()))?
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
            .collect();
        found.sort();
        files = found;
    }
    let mut items = Vec::new();
    for f in &files {
        let text = std::fs::read_to_string(f).map_err(|e| format!("{}: {e}", f.display()))?;
        items.extend(evals::parse_jsonl(&text).map_err(|e| format!("{}: {e}", f.display()))?);
    }
    println!("{} items from {} file(s)", items.len(), files.len());
    if check_only {
        return Ok(ExitCode::SUCCESS);
    }
    run_items(&cfg, &items)
}

fn run_items(cfg: &AiConfig, items: &[evals::EvalItem]) -> Result<ExitCode, String> {
    let transport = CurlTransport;
    let client = Client::new(cfg, &transport).map_err(|e| e.to_string())?;
    let cancel = Cancel::new();
    let model = client.resolve_model(&cancel).map_err(|e| e.to_string())?;
    println!("model {model} at {}", client.endpoint());
    // Ask the listing once, not before every item.
    let cfg = AiConfig {
        model,
        ..cfg.clone()
    };
    let client = Client::new(&cfg, &transport).map_err(|e| e.to_string())?;
    let results = evals::run(&client, items, &cancel, &mut |r| {
        eprintln!(
            "  {} {}/{}{}",
            r.id,
            r.passed,
            r.total,
            r.error
                .as_deref()
                .map(|e| format!(" ({e})"))
                .unwrap_or_default()
        );
    });
    print!("{}", evals::table(&results));
    Ok(if results.iter().all(|r| r.ok()) {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    })
}
