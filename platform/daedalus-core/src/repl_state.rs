//! REPL tool window (View › Tool Windows › REPL; Daedalus Functional and
//! the all-languages build): ghci, iex, utop or clj in a pseudo-terminal,
//! with the editor's selection (or the caret line) sent to it.
//!
//! Nothing starts on its own: the REPL program runs only when the user
//! presses Start. It is found on PATH or the installed toolchains, never in
//! the project. The session reuses the terminal plumbing
//! (`SpawnTerminal`, `TerminalInput`, `TerminalOutput`, `CloseTerminal`).

use std::path::PathBuf;

use crate::Language;
use crate::command::{Command, WindowId};
use crate::state::{AppState, TerminalSession};
use crate::terminal::Screen;

/// A REPL the window can start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReplKind {
    Ghci,
    Iex,
    Utop,
    Clj,
}

impl ReplKind {
    pub const ALL: [Self; 4] = [Self::Ghci, Self::Iex, Self::Utop, Self::Clj];

    /// Program started (looked up on PATH and the toolchains).
    pub fn program(self) -> &'static str {
        match self {
            Self::Ghci => "ghci",
            Self::Iex => "iex",
            Self::Utop => "utop",
            Self::Clj => "clj",
        }
    }

    /// Shown in the picker.
    pub fn title(self) -> &'static str {
        match self {
            Self::Ghci => "Haskell (ghci)",
            Self::Iex => "Elixir (iex)",
            Self::Utop => "OCaml (utop)",
            Self::Clj => "Clojure (clj)",
        }
    }

    /// `more_languages` id of its language.
    fn language_id(self) -> &'static str {
        match self {
            Self::Ghci => "haskell",
            Self::Iex => "elixir",
            Self::Utop => "ocaml",
            Self::Clj => "clojure",
        }
    }

    pub fn language(self) -> Option<Language> {
        Language::every().find(|l| l.extra().is_some_and(|e| e.id == self.language_id()))
    }

    /// The REPL for a file's language.
    pub fn for_language(lang: Language) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.language() == Some(lang))
    }

    /// The REPLs of this edition's languages.
    pub fn offered() -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(|k| k.language().is_some_and(crate::edition::allows))
    }

    /// Text sent for one input: GHCi takes several lines between `:{` and
    /// `:}`; the others read multi-line input as it comes.
    pub fn wrap_input(self, text: &str) -> String {
        let text = text.trim_end_matches(['\n', '\r']);
        let body = if self == Self::Ghci && text.contains('\n') {
            format!(":{{\n{text}\n:}}")
        } else if self == Self::Utop && !text.trim_end().ends_with(";;") {
            format!("{text};;")
        } else {
            text.to_owned()
        };
        format!("{body}\n")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplAction {
    Select(ReplKind),
    /// Start the selected REPL (explicit user action).
    Start,
    Stop,
    /// Send the editor's selection, else the caret line.
    SendSelection,
}

#[derive(Clone, Debug, Default)]
pub struct ReplUi {
    /// `None`: the first REPL of the edition (or of the active file).
    pub kind: Option<ReplKind>,
    pub session: Option<TerminalSession>,
}

impl ReplUi {
    /// The REPL the window starts.
    pub fn kind(&self, active: Option<Language>) -> Option<ReplKind> {
        self.kind
            .or_else(|| active.and_then(ReplKind::for_language))
            .filter(|k| ReplKind::offered().any(|o| o == *k))
            .or_else(|| ReplKind::offered().next())
    }

    pub fn running(&self) -> bool {
        self.session.as_ref().is_some_and(|s| s.exited.is_none())
    }
}

/// Ids of REPL sessions, apart from the Terminal's tabs.
const REPL_ID: u64 = 1 << 40;

impl AppState {
    pub(crate) fn repl_action(&mut self, action: ReplAction) {
        match action {
            ReplAction::Select(k) => {
                if !self.repl.running() {
                    self.repl.kind = Some(k);
                }
            }
            ReplAction::Start => self.start_repl(),
            ReplAction::Stop => {
                if let Some(s) = self.repl.session.take()
                    && s.exited.is_none()
                {
                    self.effects.push(Command::CloseTerminal(s.id));
                }
            }
            ReplAction::SendSelection => {
                let Some(tab) = self.active_tab() else {
                    return;
                };
                let text = tab.buffer.selected_text().unwrap_or_else(|| {
                    let line = tab.buffer.cursor_line_col().line;
                    tab.buffer.line(line).to_string()
                });
                if text.trim().is_empty() {
                    return;
                }
                if !self.repl.running() {
                    self.report("Start the REPL first (REPL › Start).", false);
                    return;
                }
                let lang = self.active_tab().map(|t| t.language);
                let (Some(kind), Some(s)) = (self.repl.kind(lang), &self.repl.session) else {
                    return;
                };
                let id = s.id;
                self.effects.push(Command::TerminalInput {
                    id,
                    bytes: kind.wrap_input(&text).into_bytes(),
                });
                self.show_window(WindowId::Repl);
            }
        }
    }

    fn start_repl(&mut self) {
        if self.repl.running() {
            return;
        }
        let lang = self.active_tab().map(|t| t.language);
        let Some(kind) = self.repl.kind(lang) else {
            self.report("No REPL for this edition's languages.", true);
            return;
        };
        let Some(program) = crate::lsp::which(kind.program()) else {
            self.report(
                format!(
                    "{} is not installed: install it (Help › Doctor), then press Start.",
                    kind.program()
                ),
                true,
            );
            return;
        };
        let id = REPL_ID + self.repl.session.as_ref().map_or(0, |s| s.id - REPL_ID + 1);
        let (cols, rows) = (120, 24);
        self.repl.kind = Some(kind);
        self.repl.session = Some(TerminalSession {
            id,
            title: kind.title().to_owned(),
            screen: Screen::new(cols, rows),
            exited: None,
        });
        let cwd = self
            .project
            .root
            .clone()
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("."));
        self.effects.push(Command::SpawnTerminal {
            id,
            shell: program,
            cwd,
            cols: cols as u16,
            rows: rows as u16,
        });
        self.show_window(WindowId::Repl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offered_follows_the_edition() {
        crate::edition::as_edition("functional", || {
            assert_eq!(ReplKind::offered().count(), 4);
        });
        crate::edition::as_edition("rust", || {
            assert_eq!(ReplKind::offered().count(), 0);
        });
    }

    #[test]
    fn input_is_wrapped_per_repl() {
        assert_eq!(ReplKind::Ghci.wrap_input("x = 1"), "x = 1\n");
        assert_eq!(
            ReplKind::Ghci.wrap_input("f 0 = 1\nf n = n\n"),
            ":{\nf 0 = 1\nf n = n\n:}\n"
        );
        assert_eq!(ReplKind::Utop.wrap_input("let x = 1"), "let x = 1;;\n");
        assert_eq!(ReplKind::Iex.wrap_input("1 + 1"), "1 + 1\n");
    }

    #[test]
    fn nothing_starts_without_start() {
        let _all = crate::edition::all_languages();
        let mut s = AppState::default();
        let fx = s.apply(Command::ShowWindow(WindowId::Repl));
        assert!(
            !fx.iter()
                .any(|c| matches!(c, Command::SpawnTerminal { .. })),
            "opening the window starts nothing: {fx:?}"
        );
        let fx = s.apply(Command::Repl(ReplAction::SendSelection));
        assert!(
            !fx.iter()
                .any(|c| matches!(c, Command::TerminalInput { .. }))
        );
        s.apply(Command::Repl(ReplAction::Select(ReplKind::Iex)));
        let fx = s.apply(Command::Repl(ReplAction::Start));
        // Started only when iex is installed; otherwise a message.
        if crate::lsp::which("iex").is_some() {
            assert!(
                fx.iter()
                    .any(|c| matches!(c, Command::SpawnTerminal { .. }))
            );
            let id = s.repl.session.as_ref().unwrap().id;
            let fx = s.apply(Command::Repl(ReplAction::Stop));
            assert_eq!(fx, vec![Command::CloseTerminal(id)]);
        } else {
            assert!(fx.is_empty() && s.repl.session.is_none());
        }
    }
}
