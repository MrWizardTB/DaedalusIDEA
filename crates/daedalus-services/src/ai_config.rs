//! Settings › AI: the local AI assistant's `[ai]` section of the config.
//!
//! Local models only and off by default: nothing is sent anywhere until the
//! user turns `enabled` on, and the endpoint must be this computer
//! (`daedalus-ai` checks it before every request). The runtime itself lives
//! in the `daedalus-ai` crate; this is only the persisted data.

use serde::{Deserialize, Serialize};

/// Which kind of local model server answers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AiBackend {
    /// Ollama (`/api/tags`, `/api/chat`).
    #[default]
    #[serde(rename = "ollama")]
    Ollama,
    /// llama.cpp `llama-server` (OpenAI-compatible routes).
    #[serde(rename = "llamacpp")]
    LlamaCpp,
    /// Any other OpenAI-compatible server running on this computer
    /// (LM Studio, vLLM, LocalAI, …): `/v1/models`, `/v1/chat/completions`.
    #[serde(rename = "openai-compatible-local")]
    OpenAiCompatibleLocal,
}

impl AiBackend {
    pub const ALL: [Self; 3] = [Self::Ollama, Self::LlamaCpp, Self::OpenAiCompatibleLocal];

    /// The value written to the config file.
    pub fn id(self) -> &'static str {
        match self {
            Self::Ollama => "ollama",
            Self::LlamaCpp => "llamacpp",
            Self::OpenAiCompatibleLocal => "openai-compatible-local",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.id() == id)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama",
            Self::LlamaCpp => "llama.cpp server",
            Self::OpenAiCompatibleLocal => "OpenAI-compatible server on this computer",
        }
    }

    /// The usual address of this kind of server.
    pub fn default_endpoint(self) -> &'static str {
        match self {
            Self::Ollama => DEFAULT_ENDPOINT,
            Self::LlamaCpp | Self::OpenAiCompatibleLocal => "http://127.0.0.1:8080",
        }
    }
}

pub const DEFAULT_ENDPOINT: &str = "http://127.0.0.1:11434";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AiConfig {
    /// Explicit opt-in: off until the user turns it on in Settings › AI.
    pub enabled: bool,
    pub backend: AiBackend,
    /// Base address of the local server; only http(s) to 127.0.0.1, ::1
    /// or localhost is ever contacted.
    pub endpoint: String,
    /// Model name as the server lists it; empty: the first one it lists.
    pub model: String,
    /// Longest wait for one answer, in seconds.
    pub timeout_s: u32,
    /// Most characters of editor context sent with a question.
    pub max_context_chars: u32,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            backend: AiBackend::Ollama,
            endpoint: DEFAULT_ENDPOINT.into(),
            model: String::new(),
            timeout_s: 120,
            max_context_chars: 12_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    #[test]
    fn off_by_default_and_local() {
        let c = Config::default();
        assert!(!c.ai.enabled);
        assert_eq!(c.ai.endpoint, "http://127.0.0.1:11434");
        assert_eq!(c.ai.backend, AiBackend::Ollama);
    }

    #[test]
    fn ai_section_round_trips() {
        let mut c = Config::default();
        c.ai.enabled = true;
        c.ai.backend = AiBackend::OpenAiCompatibleLocal;
        c.ai.model = "qwen2.5-coder:7b".into();
        let text = c.to_toml();
        assert!(
            text.contains("backend = \"openai-compatible-local\""),
            "{text}"
        );
        assert_eq!(Config::from_toml(&text).unwrap(), c);
    }

    #[test]
    fn a_bad_ai_setting_resets_only_itself() {
        let text = "[editor]\ntab_size = 2\n[ai]\nenabled = true\nbackend = \"cloud\"\nmodel = \"m\"\ntimeout_s = \"soon\"\n";
        let (c, reset) = Config::from_toml_lenient(text).unwrap();
        assert_eq!(c.editor.tab_size, 2);
        assert!(c.ai.enabled);
        assert_eq!(c.ai.model, "m");
        assert_eq!(c.ai.backend, AiBackend::Ollama);
        assert_eq!(c.ai.timeout_s, 120);
        assert!(reset.contains(&"ai.backend".to_string()), "{reset:?}");
        assert!(reset.contains(&"ai.timeout_s".to_string()), "{reset:?}");
    }

    #[test]
    fn configs_without_ai_still_load() {
        let c = Config::from_toml("[editor]\ntab_size = 3\n").unwrap();
        assert_eq!(c.ai, AiConfig::default());
    }
}
