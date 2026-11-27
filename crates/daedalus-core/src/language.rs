//! Languages the IDE knows about, keyed off file extensions.

use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Language {
    Rust,
    Kotlin,
    Python,
    TypeScript,
    Toml,
    Markdown,
    #[default]
    PlainText,
}

impl Language {
    pub fn from_path(path: &Path) -> Self {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match ext.as_str() {
            "rs" => Self::Rust,
            "kt" | "kts" => Self::Kotlin,
            "py" | "pyi" => Self::Python,
            "ts" | "tsx" | "mts" | "cts" => Self::TypeScript,
            "toml" => Self::Toml,
            "md" | "markdown" => Self::Markdown,
            _ => Self::PlainText,
        }
    }

    pub fn display_name(self) -> &'static str {
        match self {
            Self::Rust => "Rust",
            Self::Kotlin => "Kotlin",
            Self::Python => "Python",
            Self::TypeScript => "TypeScript",
            Self::Toml => "TOML",
            Self::Markdown => "Markdown",
            Self::PlainText => "Plain text",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_mapping() {
        assert_eq!(Language::from_path(Path::new("a/b.rs")), Language::Rust);
        assert_eq!(
            Language::from_path(Path::new("build.gradle.kts")),
            Language::Kotlin
        );
        assert_eq!(
            Language::from_path(Path::new("x.TSX")),
            Language::TypeScript
        );
        assert_eq!(
            Language::from_path(Path::new("README")),
            Language::PlainText
        );
    }
}
