//! Daedalus local AI layer.
//!
//! Local models only, opt-in, off by default. Nothing here talks to the
//! network until the user turns AI on (`[ai] enabled = true`), and then
//! only to a model server on this computer (127.0.0.1, ::1 or localhost):
//! [`endpoint`] checks the address, [`runtime::Client`] refuses otherwise.
//!
//! - [`endpoint`]: the local-address guard.
//! - [`runtime`]: list models, streamed chat, cancel (system `curl`).
//! - [`psi_context`]: the bounded, privacy-aware editor context.
//! - [`prompt`]: the messages for Ask / Explain Selection / Explain Error.
//! - [`evals`]: prompt sets scored by simple checks (`daedalus-ai-eval`).
//!
//! Depends on `daedalus-services` only (config, `lsp::tool_command`); no
//! UI, no application state.

pub mod endpoint;
pub mod evals;
pub mod prompt;
pub mod psi_context;
pub mod runtime;

pub use daedalus_services::ai_config::{AiBackend, AiConfig};

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
        }
    }
}

/// One chat message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub role: Role,
    pub content: String,
}

/// Why a request did not produce an answer; `Display` is the text the
/// AI window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiError {
    /// `[ai] enabled = false`.
    Off,
    /// The address and why it was refused.
    NotLocal(String, String),
    /// Nothing listens at the address.
    NoServer(String),
    ModelNotFound(String),
    /// The model runs in a cloud service (Ollama `…-cloud`): refused.
    CloudModel(String),
    /// The server lists no models.
    NoModels,
    Timeout(u32),
    Cancelled,
    /// curl could not be started.
    CurlMissing(String),
    Server(String),
    BadResponse(String),
}

impl fmt::Display for AiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Off => write!(
                f,
                "AI is off. Turn it on in Settings › AI Assistant (local)."
            ),
            Self::NotLocal(addr, why) => write!(
                f,
                "Refused {addr:?}: {why}. Only a model server on this computer \
                 (127.0.0.1, ::1 or localhost) is ever contacted."
            ),
            Self::NoServer(addr) => write!(
                f,
                "No local model server at {addr}. Start one (for example `ollama serve`) \
                 or check the address in Settings › AI Assistant (local)."
            ),
            Self::ModelNotFound(m) => write!(
                f,
                "Model not found: {m}. Install it (for example `ollama pull {m}`) \
                 or choose another in Settings › AI Assistant (local)."
            ),
            Self::CloudModel(m) => write!(
                f,
                "Refused model {m}: it runs in a cloud service, not on this computer. \
                 Choose a local model in Settings › AI Assistant (local)."
            ),
            Self::NoModels => write!(
                f,
                "The local server has no models yet (for example `ollama pull qwen2.5-coder:7b`)."
            ),
            Self::Timeout(s) => write!(f, "No answer within {s} s (Settings › AI: timeout)."),
            Self::Cancelled => write!(f, "Cancelled."),
            Self::CurlMissing(e) => write!(
                f,
                "curl could not be started ({e}); the AI assistant needs the system curl."
            ),
            Self::Server(e) => write!(f, "The local model server answered with an error: {e}"),
            Self::BadResponse(e) => write!(f, "Unexpected answer from the local server: {e}"),
        }
    }
}

impl std::error::Error for AiError {}
