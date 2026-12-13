//! Settings registry: every editable setting with its page, label and kind.
//! The Settings dialog renders from it and Search Everywhere searches it.

use crate::config::{AutoSave, BuildTool, Config};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsPage {
    #[default]
    Appearance,
    Keymap,
    Editor,
    FileTemplates,
    Build,
    Compiler,
    Gradle,
    Plugins,
    LanguageServers,
    VersionControl,
    Tools,
    Toolchains,
    /// The local AI assistant (not in the education edition).
    Ai,
}

impl SettingsPage {
    /// Navigation order (children follow their parent).
    pub const ALL: [Self; 13] = [
        Self::Appearance,
        Self::Keymap,
        Self::Editor,
        Self::FileTemplates,
        Self::Build,
        Self::Compiler,
        Self::Gradle,
        Self::Toolchains,
        Self::Plugins,
        Self::LanguageServers,
        Self::VersionControl,
        Self::Tools,
        Self::Ai,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Appearance => "Appearance & Behavior",
            Self::Keymap => "Keymap",
            Self::Editor => "Editor",
            Self::FileTemplates => "File and Code Templates",
            Self::Build => "Build, Execution, Deployment",
            Self::Compiler => "Compiler",
            Self::Gradle => "Gradle",
            Self::Plugins => "Plugins",
            Self::LanguageServers => "Language Servers",
            Self::VersionControl => "Version Control",
            Self::Tools => "Tools",
            Self::Toolchains => "Toolchains",
            Self::Ai => "AI Assistant (local)",
        }
    }

    /// Whether the page exists in this edition: the education edition
    /// keeps appearance, keys, editor, toolchains and tools only.
    pub fn in_edition(self) -> bool {
        // Gradle settings only where Gradle projects can be opened.
        if self == Self::Gradle
            && !crate::edition::allows_any(&[crate::Language::Java, crate::Language::Kotlin])
        {
            return false;
        }
        !(crate::edition::is_edu()
            && matches!(
                self,
                Self::Build
                    | Self::Compiler
                    | Self::Gradle
                    | Self::Plugins
                    | Self::LanguageServers
                    | Self::VersionControl
                    | Self::Ai
            ))
    }

    pub fn parent(self) -> Option<Self> {
        match self {
            // Without the Build page (education edition) Toolchains is top level.
            Self::Toolchains if crate::edition::is_edu() => None,
            Self::Compiler | Self::Gradle | Self::Toolchains => Some(Self::Build),
            Self::FileTemplates => Some(Self::Editor),
            _ => None,
        }
    }

    /// "Build, Execution, Deployment" style trail: the parent page.
    pub fn breadcrumb(self) -> String {
        self.parent().map_or_else(String::new, |p| p.title().into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingKind {
    Bool,
    Int {
        min: i64,
        max: i64,
    },
    /// One of several labelled options.
    Choice(&'static [&'static str]),
    Text,
    /// Text value picked from a list the UI provides (themes, fonts).
    Picker,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingValue {
    Bool(bool),
    Int(i64),
    Choice(usize),
    Text(String),
}

#[derive(Clone, Copy, Debug)]
pub struct SettingDef {
    pub id: &'static str,
    pub page: SettingsPage,
    /// Heading the setting is grouped under on its page.
    pub group: &'static str,
    pub label: &'static str,
    pub kind: SettingKind,
}

const BUILD_TOOLS: &[&str] = &["Gradle", "Maven", "Daedalus Native"];
/// Order of `updates::CHANNELS`.
const UPDATE_CHANNELS: &[&str] = &[
    "Stable: tested releases",
    "Beta: the next version, nearly finished",
    "Alpha: the newest builds, for testing",
];
/// Order of `ai_config::AiBackend::ALL`.
const AI_BACKENDS: &[&str] = &[
    "Ollama",
    "llama.cpp server",
    "OpenAI-compatible server on this computer",
];
const AUTOSAVE: &[&str] = &[
    "Off",
    "After 1 second without typing",
    "When the window loses focus",
];

macro_rules! def {
    ($id:literal, $page:ident, $group:literal, $label:literal, $kind:expr) => {
        SettingDef {
            id: $id,
            page: SettingsPage::$page,
            group: $group,
            label: $label,
            kind: $kind,
        }
    };
}

use SettingKind::*;

pub static DEFS: &[SettingDef] = &[
    def!(
        "appearance.zoom",
        Appearance,
        "Zoom",
        "UI zoom (%)",
        Int { min: 50, max: 250 }
    ),
    def!("appearance.theme", Appearance, "Theme", "Theme", Picker),
    def!(
        "appearance.splash",
        Appearance,
        "Startup",
        "Show splash screen",
        Bool
    ),
    def!(
        "appearance.ui_font",
        Appearance,
        "Fonts",
        "Interface font",
        Picker
    ),
    def!(
        "appearance.editor_font",
        Appearance,
        "Fonts",
        "Editor font",
        Picker
    ),
    def!(
        "editor.tab_size",
        Editor,
        "Indentation",
        "Tab size",
        Int { min: 1, max: 16 }
    ),
    def!(
        "editor.insert_spaces",
        Editor,
        "Indentation",
        "Insert spaces instead of tabs",
        Bool
    ),
    def!("editor.minimap", Editor, "Appearance", "Show minimap", Bool),
    def!(
        "editor.font_size",
        Editor,
        "Appearance",
        "Font size (px)",
        Int { min: 9, max: 32 }
    ),
    def!(
        "editor.line_spacing",
        Editor,
        "Appearance",
        "Line spacing (% of font size)",
        Int { min: 100, max: 250 }
    ),
    def!(
        "editor.show_whitespace",
        Editor,
        "Appearance",
        "Show whitespace (· for spaces, → for tabs)",
        Bool
    ),
    def!(
        "editor.current_line",
        Editor,
        "Appearance",
        "Highlight current line",
        Bool
    ),
    def!(
        "editor.auto_completion",
        Editor,
        "Code Completion",
        "Show suggestions as you type",
        Bool
    ),
    def!(
        "editor.trim_trailing",
        Editor,
        "On Save",
        "Remove trailing whitespace (not on the caret's line; kept in Markdown)",
        Bool
    ),
    def!(
        "editor.final_newline",
        Editor,
        "On Save",
        "Ensure the file ends with a line break",
        Bool
    ),
    def!(
        "editor.autosave",
        Editor,
        "On Save",
        "Save files automatically",
        Choice(AUTOSAVE)
    ),
    def!(
        "build.tool",
        Compiler,
        "Build tool",
        "Build tool",
        Choice(BUILD_TOOLS)
    ),
    def!(
        "build.cargo_args",
        Compiler,
        "Cargo",
        "Extra cargo arguments",
        Text
    ),
    def!(
        "gradle.wrapper",
        Gradle,
        "Gradle",
        "Use the Gradle wrapper (gradlew)",
        Bool
    ),
    def!("gradle.offline", Gradle, "Gradle", "Offline mode", Bool),
    def!(
        "build.rerun_on_save",
        Compiler,
        "Run",
        "Re-run the last run configuration on save",
        Bool
    ),
    def!(
        "build.build_on_save",
        Compiler,
        "Build",
        "Build the project on save (when nothing is re-run)",
        Bool
    ),
    def!(
        "vcs.sign_off",
        VersionControl,
        "Commit",
        "Sign-off commits by default",
        Bool
    ),
    def!(
        "vcs.pre_commit",
        VersionControl,
        "Commit",
        "Run pre-commit hooks",
        Bool
    ),
    def!(
        "tools.shell",
        Tools,
        "Terminal",
        "Shell path (empty: $SHELL)",
        Text
    ),
    def!(
        "updates.check_on_start",
        Tools,
        "Updates",
        "Check for updates when the IDE starts (once a day)",
        Bool
    ),
    def!(
        "updates.channel",
        Tools,
        "Updates",
        "Release channel",
        Choice(UPDATE_CHANNELS)
    ),
    def!(
        "ai.enabled",
        Ai,
        "Local AI",
        "Use a local AI model (off by default; nothing leaves this computer)",
        Bool
    ),
    def!(
        "ai.backend",
        Ai,
        "Server",
        "Server kind",
        Choice(AI_BACKENDS)
    ),
    def!(
        "ai.endpoint",
        Ai,
        "Server",
        "Address (only 127.0.0.1, ::1 or localhost)",
        Text
    ),
    def!(
        "ai.model",
        Ai,
        "Server",
        "Model (empty: the first one the server lists)",
        Text
    ),
    def!(
        "ai.timeout_s",
        Ai,
        "Limits",
        "Answer timeout (seconds)",
        Int { min: 5, max: 900 }
    ),
    def!(
        "ai.max_context_chars",
        Ai,
        "Limits",
        "Most characters of editor context sent with a question",
        Int {
            min: 500,
            max: 200_000
        }
    ),
];

pub fn def(id: &str) -> Option<&'static SettingDef> {
    DEFS.iter().find(|d| d.id == id)
}

pub fn page_defs(page: SettingsPage) -> impl Iterator<Item = &'static SettingDef> {
    DEFS.iter()
        .filter(move |d| d.page == page && def_in_edition(d.id))
}

/// Settings for one build tool show only in editions that can open its
/// projects: the Gradle/Maven choice for Java and Kotlin, cargo arguments
/// for Rust.
pub fn def_in_edition(id: &str) -> bool {
    use crate::Language::{Java, Kotlin, Rust};
    if id == "build.tool" || id.starts_with("gradle.") {
        crate::edition::allows_any(&[Java, Kotlin])
    } else if id == "build.cargo_args" {
        crate::edition::allows(Rust)
    } else {
        true
    }
}

fn tool_index(t: BuildTool) -> usize {
    match t {
        BuildTool::Gradle => 0,
        BuildTool::Maven => 1,
        BuildTool::DaedalusNative => 2,
    }
}

impl Config {
    pub fn get(&self, id: &str) -> Option<SettingValue> {
        use SettingValue as V;
        Some(match id {
            "appearance.zoom" => V::Int(self.appearance.zoom_percent.into()),
            "appearance.theme" => V::Text(self.appearance.theme.clone()),
            "appearance.splash" => V::Bool(self.appearance.show_splash),
            "appearance.ui_font" => V::Text(self.appearance.ui_font.clone()),
            "appearance.editor_font" => V::Text(self.appearance.editor_font.clone()),
            "editor.line_spacing" => V::Int(self.editor.line_spacing.into()),
            "editor.show_whitespace" => V::Bool(self.editor.show_whitespace),
            "editor.autosave" => V::Choice(self.editor.autosave as usize),
            "editor.tab_size" => V::Int(self.editor.tab_size.into()),
            "editor.insert_spaces" => V::Bool(self.editor.insert_spaces),
            "editor.minimap" => V::Bool(self.editor.show_minimap),
            "editor.current_line" => V::Bool(self.editor.highlight_current_line),
            "editor.auto_completion" => V::Bool(self.editor.auto_completion),
            "editor.font_size" => V::Int(self.editor.font_size.into()),
            "editor.trim_trailing" => V::Bool(self.editor.trim_trailing_whitespace),
            "editor.final_newline" => V::Bool(self.editor.ensure_final_newline),
            "build.tool" => V::Choice(tool_index(self.build.tool)),
            "build.cargo_args" => V::Text(self.build.cargo_args.clone()),
            "gradle.wrapper" => V::Bool(self.build.gradle_use_wrapper),
            "gradle.offline" => V::Bool(self.build.gradle_offline),
            "build.rerun_on_save" => V::Bool(self.build.rerun_on_save),
            "build.build_on_save" => V::Bool(self.build.build_on_save),
            "vcs.sign_off" => V::Bool(self.vcs.sign_off),
            "vcs.pre_commit" => V::Bool(self.vcs.run_pre_commit),
            "tools.shell" => V::Text(self.tools.shell.clone()),
            "updates.check_on_start" => V::Bool(self.updates.check_on_start),
            "updates.channel" => {
                let current = crate::updates::this_product().1;
                let ch = crate::updates::effective_channel(&self.updates.channel, current);
                V::Choice(
                    crate::updates::CHANNELS
                        .iter()
                        .position(|c| *c == ch)
                        .unwrap_or(0),
                )
            }
            "ai.enabled" => V::Bool(self.ai.enabled),
            "ai.backend" => V::Choice(
                crate::ai_config::AiBackend::ALL
                    .iter()
                    .position(|b| *b == self.ai.backend)
                    .unwrap_or(0),
            ),
            "ai.endpoint" => V::Text(self.ai.endpoint.clone()),
            "ai.model" => V::Text(self.ai.model.clone()),
            "ai.timeout_s" => V::Int(self.ai.timeout_s.into()),
            "ai.max_context_chars" => V::Int(self.ai.max_context_chars.into()),
            _ => return None,
        })
    }

    /// Whether setting `id` still has its default value.
    pub fn is_default(&self, id: &str) -> bool {
        self.get(id) == Config::default().get(id)
    }

    /// Set a value; ints are clamped to the setting's range. Returns false for
    /// an unknown id or a value of the wrong kind.
    pub fn set(&mut self, id: &str, value: SettingValue) -> bool {
        use SettingValue as V;
        let Some(d) = def(id) else {
            return false;
        };
        let value = match (d.kind, value) {
            (SettingKind::Int { min, max }, V::Int(n)) => V::Int(n.clamp(min, max)),
            (SettingKind::Choice(opts), V::Choice(i)) if i < opts.len() => V::Choice(i),
            (SettingKind::Bool, v @ V::Bool(_))
            | (SettingKind::Text | SettingKind::Picker, v @ V::Text(_)) => v,
            _ => return false,
        };
        let int = |v: &V| match v {
            V::Int(n) => *n as u32,
            _ => 0,
        };
        let flag = |v: &V| matches!(v, V::Bool(true));
        let text = |v: &V| match v {
            V::Text(t) => t.clone(),
            _ => String::new(),
        };
        let choice = |v: &V| match v {
            V::Choice(i) => *i,
            _ => 0,
        };
        match id {
            "appearance.zoom" => self.appearance.zoom_percent = int(&value),
            "appearance.theme" => self.appearance.theme = text(&value),
            "appearance.splash" => self.appearance.show_splash = flag(&value),
            "appearance.ui_font" => self.appearance.ui_font = text(&value),
            "appearance.editor_font" => self.appearance.editor_font = text(&value),
            "editor.line_spacing" => self.editor.line_spacing = int(&value),
            "editor.show_whitespace" => self.editor.show_whitespace = flag(&value),
            "editor.autosave" => {
                self.editor.autosave =
                    [AutoSave::Off, AutoSave::AfterDelay, AutoSave::OnFocusLoss][choice(&value)]
            }
            "editor.tab_size" => self.editor.tab_size = int(&value),
            "editor.insert_spaces" => self.editor.insert_spaces = flag(&value),
            "editor.minimap" => self.editor.show_minimap = flag(&value),
            "editor.current_line" => self.editor.highlight_current_line = flag(&value),
            "editor.auto_completion" => self.editor.auto_completion = flag(&value),
            "editor.font_size" => self.editor.font_size = int(&value),
            "editor.trim_trailing" => self.editor.trim_trailing_whitespace = flag(&value),
            "editor.final_newline" => self.editor.ensure_final_newline = flag(&value),
            "build.tool" => {
                self.build.tool = [
                    BuildTool::Gradle,
                    BuildTool::Maven,
                    BuildTool::DaedalusNative,
                ][choice(&value)]
            }
            "build.cargo_args" => self.build.cargo_args = text(&value),
            "gradle.wrapper" => self.build.gradle_use_wrapper = flag(&value),
            "gradle.offline" => self.build.gradle_offline = flag(&value),
            "build.rerun_on_save" => self.build.rerun_on_save = flag(&value),
            "build.build_on_save" => self.build.build_on_save = flag(&value),
            "vcs.sign_off" => self.vcs.sign_off = flag(&value),
            "vcs.pre_commit" => self.vcs.run_pre_commit = flag(&value),
            "tools.shell" => self.tools.shell = text(&value),
            "updates.check_on_start" => self.updates.check_on_start = flag(&value),
            "updates.channel" => {
                self.updates.channel = crate::updates::CHANNELS
                    .get(choice(&value))
                    .copied()
                    .unwrap_or("stable")
                    .to_owned()
            }
            "ai.enabled" => self.ai.enabled = flag(&value),
            "ai.backend" => {
                let b = crate::ai_config::AiBackend::ALL[choice(&value)];
                // Follow the new kind's usual address unless one was typed.
                let typed = crate::ai_config::AiBackend::ALL
                    .iter()
                    .all(|o| o.default_endpoint() != self.ai.endpoint);
                if !typed {
                    self.ai.endpoint = b.default_endpoint().into();
                }
                self.ai.backend = b;
            }
            "ai.endpoint" => self.ai.endpoint = text(&value),
            "ai.model" => self.ai.model = text(&value),
            "ai.timeout_s" => self.ai.timeout_s = int(&value),
            "ai.max_context_chars" => self.ai.max_context_chars = int(&value),
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_def_round_trips_through_get_and_set() {
        let mut c = Config::default();
        for d in DEFS {
            let v = c
                .get(d.id)
                .unwrap_or_else(|| panic!("no getter for {}", d.id));
            let changed = match (&d.kind, v) {
                (SettingKind::Bool, SettingValue::Bool(b)) => SettingValue::Bool(!b),
                (SettingKind::Int { min, .. }, SettingValue::Int(_)) => SettingValue::Int(*min + 1),
                (SettingKind::Choice(o), SettingValue::Choice(i)) => {
                    SettingValue::Choice((i + 1) % o.len())
                }
                (SettingKind::Text | SettingKind::Picker, SettingValue::Text(t)) => {
                    SettingValue::Text(t + "x")
                }
                (k, v) => panic!("{} kind {k:?} but value {v:?}", d.id),
            };
            assert!(c.set(d.id, changed.clone()), "{}", d.id);
            assert_eq!(c.get(d.id), Some(changed), "{}", d.id);
        }
    }

    #[test]
    fn set_validates_kind_and_range() {
        let mut c = Config::default();
        assert!(!c.set("editor.tab_size", SettingValue::Bool(true)));
        assert!(!c.set("nope", SettingValue::Bool(true)));
        assert!(c.set("editor.tab_size", SettingValue::Int(999)));
        assert_eq!(c.editor.tab_size, 16);
        assert!(!c.set("build.tool", SettingValue::Choice(7)));
    }

    #[test]
    fn pages_have_titles_and_breadcrumbs() {
        assert_eq!(
            SettingsPage::Gradle.breadcrumb(),
            "Build, Execution, Deployment"
        );
        assert_eq!(SettingsPage::Editor.breadcrumb(), "");
        assert!(page_defs(SettingsPage::Compiler).count() >= 3);
    }
}
