//! The AI Assistant tool window (Tools › AI Assistant, Ctrl+Alt+I): local
//! models only, off by default.
//!
//! The reducer builds the question (a bounded slice of the active editor,
//! see `daedalus_ai::psi_context`) and returns an [`AiEffect`]; the app
//! shell runs it on a thread with `daedalus_ai::runtime` and sends the
//! answer back as [`AiAction::Chunk`] / [`AiAction::Finished`]. Nothing is
//! requested while `[ai] enabled` is off, and nothing is requested without
//! an explicit action (opening a project or a file asks no model).
//! Not in the education edition (`Command::in_edition`).

use daedalus_ai::prompt::{self, Task};
use daedalus_ai::psi_context::{self, LangSource, PsiSource};
use daedalus_ai::{AiConfig, AiError, Message};

use crate::command::{Command, WindowId};
use crate::lsp::Severity;
use crate::state::AppState;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiAction {
    /// The prompt box changed.
    SetPrompt(String),
    /// Send the editor context with questions (on by default).
    ToggleContext,
    /// Ask the prompt box's question.
    Ask,
    ExplainSelection,
    /// Explain the error or warning on the caret line.
    ExplainError,
    Cancel,
    /// Put the answer's first code block (or the answer) at the caret.
    Insert,
    Copy,
    Clear,
    /// Settings › AI: list the server's models with the draft settings.
    TestConnection,
    /// From the app's AI thread: part of answer `id`.
    Chunk {
        id: u64,
        text: String,
    },
    /// From the app's AI thread: answer `id` ended (the model that answered,
    /// or why not).
    Finished {
        id: u64,
        result: Result<String, String>,
    },
    /// From the app: the models Test connection found, or why not.
    Tested(Result<Vec<String>, String>),
}

/// Work for the app shell (`Command::AiRun`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AiEffect {
    /// Ask the model; a running request is cancelled first.
    Start {
        id: u64,
        config: AiConfig,
        messages: Vec<Message>,
    },
    Cancel(u64),
    ListModels(AiConfig),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AiUi {
    pub prompt: String,
    /// Send the selection / enclosing symbol / outline with questions.
    pub include_context: bool,
    /// The question being answered and what context went with it.
    pub question: String,
    pub context: String,
    pub answer: String,
    /// The model that answered.
    pub model: String,
    /// Request in flight.
    pub running: Option<u64>,
    pub error: Option<String>,
    /// Settings › AI › Test connection.
    pub testing: bool,
    pub test_result: Option<Result<Vec<String>, String>>,
    last_id: u64,
}

impl Default for AiUi {
    fn default() -> Self {
        Self {
            prompt: String::new(),
            include_context: true,
            question: String::new(),
            context: String::new(),
            answer: String::new(),
            model: String::new(),
            running: None,
            error: None,
            testing: false,
            test_result: None,
            last_id: 0,
        }
    }
}

impl AppState {
    /// Returns the effect for the app shell, if any.
    pub(crate) fn ai_action(&mut self, action: AiAction) -> Option<Command> {
        match action {
            AiAction::SetPrompt(p) => self.ai.prompt = p,
            AiAction::ToggleContext => self.ai.include_context = !self.ai.include_context,
            AiAction::Ask => {
                let q = self.ai.prompt.trim().to_owned();
                if q.is_empty() {
                    self.ai.error = Some("Type a question first.".into());
                    return None;
                }
                return self.ai_start(Task::Ask(q));
            }
            AiAction::ExplainSelection => {
                let selected = self
                    .active_tab()
                    .and_then(|t| t.buffer.selection())
                    .is_some_and(|r| !r.is_empty());
                if !selected {
                    self.show_window(WindowId::Ai);
                    self.ai.error = Some("Select some code in the editor first.".into());
                    return None;
                }
                return self.ai_start(Task::ExplainSelection);
            }
            AiAction::ExplainError => match self.diagnostic_at_caret() {
                Some((message, line)) => {
                    return self.ai_start(Task::ExplainError { message, line });
                }
                None => {
                    self.show_window(WindowId::Ai);
                    self.ai.error = Some("No error or warning on the caret's line.".into());
                }
            },
            AiAction::Cancel => {
                if let Some(id) = self.ai.running.take() {
                    self.ai.error = Some(AiError::Cancelled.to_string());
                    return Some(Command::AiRun(AiEffect::Cancel(id)));
                }
            }
            AiAction::Insert => {
                let text = prompt::insertable(&self.ai.answer);
                if text.is_empty() {
                    return None;
                }
                match self.active_tab_mut() {
                    Some(tab) => tab.buffer.insert_at_cursor(&text),
                    None => self.report("Open a file to insert the answer into.", true),
                }
            }
            AiAction::Copy => {
                if !self.ai.answer.is_empty() {
                    self.clipboard_out = Some(self.ai.answer.clone());
                }
            }
            AiAction::Clear => {
                let keep = (self.ai.include_context, self.ai.last_id, self.ai.running);
                if let Some(id) = keep.2 {
                    self.ai = AiUi::default();
                    self.ai.include_context = keep.0;
                    self.ai.last_id = keep.1;
                    return Some(Command::AiRun(AiEffect::Cancel(id)));
                }
                self.ai = AiUi {
                    include_context: keep.0,
                    last_id: keep.1,
                    ..AiUi::default()
                };
            }
            AiAction::TestConnection => {
                // The settings as being edited, not as saved.
                let cfg = self
                    .settings
                    .draft
                    .as_ref()
                    .map_or_else(|| self.config.ai.clone(), |d| d.ai.clone());
                if let Err(e) = check(&cfg) {
                    self.ai.testing = false;
                    self.ai.test_result = Some(Err(e.to_string()));
                    return None;
                }
                self.ai.testing = true;
                self.ai.test_result = None;
                return Some(Command::AiRun(AiEffect::ListModels(cfg)));
            }
            AiAction::Chunk { id, text } => {
                if self.ai.running == Some(id) {
                    self.ai.answer.push_str(&text);
                }
            }
            AiAction::Finished { id, result } => {
                if self.ai.running == Some(id) {
                    self.ai.running = None;
                    match result {
                        Ok(model) => self.ai.model = model,
                        Err(e) => self.ai.error = Some(e),
                    }
                }
            }
            AiAction::Tested(r) => {
                self.ai.testing = false;
                self.ai.test_result = Some(r);
            }
        }
        None
    }

    fn ai_start(&mut self, task: Task) -> Option<Command> {
        self.show_window(WindowId::Ai);
        let cfg = self.config.ai.clone();
        if let Err(e) = check(&cfg) {
            self.ai.error = Some(e.to_string());
            return None;
        }
        let ctx = match self.active_tab() {
            Some(tab) => {
                let src = PsiSource {
                    lang: LangSource {
                        root: self.project.root.as_deref(),
                        path: tab.path.as_deref(),
                        language: tab.language,
                        buffer: &tab.buffer,
                        syntax: tab.syntax.as_ref(),
                    },
                    psi: tab.psi.fresh(tab.buffer.version()).map(|f| &**f),
                };
                let max = cfg.max_context_chars as usize;
                if self.ai.include_context {
                    psi_context::build(&src, max)
                } else if task == Task::ExplainSelection {
                    // Context off: the selection the user asks about only.
                    psi_context::selection_only(&src, max)
                } else {
                    psi_context::EditorContext::default()
                }
            }
            None => psi_context::EditorContext::default(),
        };
        let messages = prompt::messages(&task, &ctx);
        self.ai.last_id += 1;
        let id = self.ai.last_id;
        self.ai.question = task.title();
        self.ai.context = if ctx.text.is_empty() && ctx.notes.is_empty() {
            "No editor context sent".into()
        } else {
            format!("Sent {}", ctx.summary())
        };
        self.ai.answer.clear();
        self.ai.model.clear();
        self.ai.error = None;
        self.ai.running = Some(id);
        Some(Command::AiRun(AiEffect::Start {
            id,
            config: cfg,
            messages,
        }))
    }

    /// The most severe diagnostic on the caret's line of the active file:
    /// its message and one-based line.
    fn diagnostic_at_caret(&self) -> Option<(String, usize)> {
        let tab = self.active_tab()?;
        let path = tab.path.as_ref()?;
        let line = tab.buffer.cursor_line_col().line;
        let rank = |s: Severity| match s {
            Severity::Error => 0,
            Severity::Warning => 1,
            _ => 2,
        };
        self.problems
            .by_file
            .get(path)?
            .iter()
            .filter(|d| d.line <= line && line <= d.end_line.max(d.line))
            .min_by_key(|d| rank(d.severity))
            .map(|d| (d.message.clone(), d.line + 1))
    }
}

/// Off, or not a local address: why no request may be made.
fn check(cfg: &AiConfig) -> Result<(), AiError> {
    if !cfg.enabled {
        return Err(AiError::Off);
    }
    daedalus_ai::endpoint::parse(&cfg.endpoint)
        .map(drop)
        .map_err(|e| AiError::NotLocal(cfg.endpoint.clone(), e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TextBuffer;
    use crate::state::EditorTab;

    /// The education edition has no AI: every AI command is dropped.
    #[test]
    fn academy_drops_ai_commands() {
        if !crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("let x = 1;\n");
        s.config.ai.enabled = true;
        let effects = s.apply(Command::Ai(AiAction::Ask));
        assert!(!effects.iter().any(is_ai_effect), "{effects:?}");
    }

    fn is_ai_effect(c: &Command) -> bool {
        matches!(c, Command::AiRun(_))
    }

    fn with_tab(text: &str) -> AppState {
        let mut s = AppState::default();
        let mut buffer = TextBuffer::from_text(text);
        buffer.set_cursor(0, false);
        buffer.set_cursor(5, true);
        s.editors.push(EditorTab::new("main.rs", None, buffer));
        s.active_editor = Some(0);
        s
    }

    #[test]
    fn disabled_ai_asks_nothing() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("let x = 1;\n");
        assert!(!s.config.ai.enabled);
        s.apply(Command::Ai(AiAction::SetPrompt("why?".into())));
        for a in [
            AiAction::Ask,
            AiAction::ExplainSelection,
            AiAction::TestConnection,
        ] {
            let effects = s.apply(Command::Ai(a.clone()));
            assert!(!effects.iter().any(is_ai_effect), "{a:?}: {effects:?}");
        }
        assert_eq!(
            s.ai.error.as_deref(),
            Some(AiError::Off.to_string().as_str())
        );
        assert!(s.ai.running.is_none());
        assert!(matches!(&s.ai.test_result, Some(Err(e)) if e.starts_with("AI is off")));
    }

    #[test]
    fn a_non_local_endpoint_is_refused_in_the_state_too() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("let x = 1;\n");
        s.config.ai.enabled = true;
        s.config.ai.endpoint = "https://api.example.com".into();
        s.apply(Command::Ai(AiAction::SetPrompt("why?".into())));
        let effects = s.apply(Command::Ai(AiAction::Ask));
        assert!(!effects.iter().any(is_ai_effect));
        assert!(s.ai.error.as_deref().unwrap().starts_with("Refused"));
    }

    #[test]
    fn enabled_ai_asks_with_bounded_context_and_streams() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("let x = 1;\nlet y = 2;\n");
        s.config.ai.enabled = true;
        let effects = s.apply(Command::Ai(AiAction::ExplainSelection));
        let Some(Command::AiRun(AiEffect::Start {
            id,
            config,
            messages,
        })) = effects.into_iter().find(is_ai_effect)
        else {
            panic!("no request");
        };
        assert!(config.enabled);
        // No project: only the selection goes with it.
        assert!(messages[1].content.contains("let x"), "{messages:?}");
        assert!(!messages[1].content.contains("let y"));
        assert!(s.is_window_open(WindowId::Ai));
        s.apply(Command::Ai(AiAction::Chunk {
            id,
            text: "It ".into(),
        }));
        s.apply(Command::Ai(AiAction::Chunk {
            id: id + 7,
            text: "stale".into(),
        }));
        s.apply(Command::Ai(AiAction::Chunk {
            id,
            text: "binds x.".into(),
        }));
        s.apply(Command::Ai(AiAction::Finished {
            id,
            result: Ok("tiny".into()),
        }));
        assert_eq!(s.ai.answer, "It binds x.");
        assert_eq!(s.ai.model, "tiny");
        assert!(s.ai.running.is_none());
        s.apply(Command::Ai(AiAction::Copy));
        assert_eq!(s.clipboard_out.as_deref(), Some("It binds x."));
    }

    #[test]
    fn cancel_stops_the_request_and_ignores_late_chunks() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("let x = 1;\n");
        s.config.ai.enabled = true;
        s.apply(Command::Ai(AiAction::SetPrompt("q".into())));
        let effects = s.apply(Command::Ai(AiAction::Ask));
        assert!(effects.iter().any(is_ai_effect));
        let id = s.ai.running.unwrap();
        let effects = s.apply(Command::Ai(AiAction::Cancel));
        assert!(effects.contains(&Command::AiRun(AiEffect::Cancel(id))));
        s.apply(Command::Ai(AiAction::Chunk {
            id,
            text: "late".into(),
        }));
        assert_eq!(s.ai.answer, "");
        assert_eq!(s.ai.error.as_deref(), Some("Cancelled."));
    }

    #[test]
    fn opening_a_project_and_files_asks_no_model() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample-project");
        let mut s = AppState::default();
        // Even with AI turned on, only an explicit action asks.
        s.config.ai.enabled = true;
        let mut effects = s.apply(Command::OpenProject(root.clone()));
        for e in std::fs::read_dir(root.join("src")).unwrap().flatten() {
            if e.path().is_file() {
                effects.extend(s.apply(Command::OpenFile(e.path())));
            }
        }
        effects.extend(s.apply(Command::ShowWindow(WindowId::Ai)));
        assert!(!s.editors.is_empty());
        assert!(!effects.iter().any(is_ai_effect), "{effects:?}");
        assert!(s.ai.running.is_none());
    }

    #[test]
    fn context_off_sends_only_the_selection() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample-project");
        let mut s = AppState::default();
        s.config.ai.enabled = true;
        s.apply(Command::OpenProject(root.clone()));
        s.apply(Command::OpenFile(root.join("src/main.rs")));
        let text = s.active_tab().unwrap().buffer.rope().to_string();
        let tab = s.active_tab_mut().unwrap();
        tab.buffer.set_cursor(0, false);
        tab.buffer.set_cursor(4, true);
        let selected = text.chars().take(4).collect::<String>();
        let ask = |s: &mut AppState, a: AiAction| -> String {
            let effects = s.apply(Command::Ai(a));
            match effects.into_iter().find(is_ai_effect) {
                Some(Command::AiRun(AiEffect::Start { messages, .. })) => {
                    messages[1].content.clone()
                }
                other => panic!("{other:?}"),
            }
        };
        let full = ask(&mut s, AiAction::ExplainSelection);
        assert!(full.contains("File: src/main.rs"), "{full}");
        s.apply(Command::Ai(AiAction::ToggleContext));
        let only = ask(&mut s, AiAction::ExplainSelection);
        assert!(only.contains(&selected));
        assert!(!only.contains("File:") && !only.contains("outline") && !only.contains("Imports"));
        s.apply(Command::Ai(AiAction::SetPrompt("what now?".into())));
        assert_eq!(ask(&mut s, AiAction::Ask), "what now?");
    }

    #[test]
    fn explain_error_sends_the_caret_lines_diagnostic() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("fn main() {\n    let x: u8 = \"a\";\n}\n");
        s.config.ai.enabled = true;
        let path = std::path::PathBuf::from("/project/src/main.rs");
        s.editors[0].path = Some(path.clone());
        let effects = s.apply(Command::Ai(AiAction::ExplainError));
        assert!(!effects.iter().any(is_ai_effect));
        assert!(s.ai.error.as_deref().unwrap().starts_with("No error"));
        s.apply(Command::Diagnostics {
            path: path.clone(),
            items: vec![crate::lsp::Diagnostic {
                path,
                line: 1,
                col: 16,
                end_line: 1,
                end_col: 19,
                unit: crate::lsp::ColumnUnit::Utf16,
                severity: Severity::Error,
                message: "mismatched types".into(),
                source: None,
                code: None,
            }],
        });
        let tab = s.active_tab_mut().unwrap();
        tab.buffer.set_cursor(15, false);
        let effects = s.apply(Command::Ai(AiAction::ExplainError));
        let Some(Command::AiRun(AiEffect::Start { messages, .. })) =
            effects.into_iter().find(is_ai_effect)
        else {
            panic!("no request");
        };
        assert!(messages[1].content.contains("mismatched types"));
        assert!(messages[1].content.contains("line 2"));
        assert!(s.ai.question.starts_with("Explain the error on line 2"));
    }

    #[test]
    fn insert_puts_the_code_block_at_the_caret() {
        // Daedalus Academy drops Command::Ai (Command::in_edition).
        if crate::edition::is_edu() {
            return;
        }
        let mut s = with_tab("");
        s.ai.answer = "Try:\n```rust\nlet z = 3;\n```\n".into();
        s.apply(Command::Ai(AiAction::Insert));
        assert_eq!(
            s.active_tab().unwrap().buffer.rope().to_string(),
            "let z = 3;"
        );
    }
}
