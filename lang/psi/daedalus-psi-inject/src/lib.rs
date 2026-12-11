//! # daedalus-psi-inject
//!
//! Language injections: code of one language inside a file of another.
//!
//! - **String literals** (Python, Rust, JavaScript, TypeScript, PHP, Java,
//!   Kotlin, Go, C-likes): SQL when the decoded text reads as a statement
//!   ([`sql::looks_like_sql`], heuristic), or any language named by a
//!   `language=<id>` comment on the line before the statement (or on the
//!   same line), as in JetBrains IDEs: `// language=sql`, `# language=SQL`,
//!   `/* language=html */`.
//! - **Blocks**: `<script>` / `<style>` of HTML, Vue and Svelte files (the
//!   `lang` / `type` attribute picks the language,
//!   [`daedalus_lang::syntax::block_language`]); HTML template text of PHP.
//!
//! Each [`Injection`] carries the injected text (escapes decoded,
//! interpolations replaced by `?`) and an [`OffsetMap`] between it and the
//! host file. [`parse_injection`] builds the nested PSI file;
//! [`highlights`] colours the injected text and maps the colours back to
//! host byte ranges (the editor paints them over the string).
//!
//! Depends on psi-core, psi-parser and lang only, so psi-resolve can use
//! it (`resolve_cross_language`).

pub mod map;
pub mod sql;

use std::path::Path;

use daedalus_lang::Language;
use daedalus_lang::buffer::TextBuffer;
use daedalus_lang::syntax::Highlight;
use daedalus_psi_core::{PsiElement, PsiFile, PsiKind, TextRange};

pub use map::{Escapes, OffsetMap, Segment, SegmentKind};

/// Why a range was taken for another language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InjectionReason {
    /// The string's text looks like SQL (heuristic).
    Heuristic,
    /// A `language=…` comment names it.
    Marker,
    /// An HTML `<script>` / `<style>` block or PHP template text.
    Block,
}

/// Code of another language inside the host file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Injection {
    pub language: Language,
    /// The host element (the string literal, the `raw_text` of a block);
    /// for PHP template text, the first piece.
    pub element: PsiElement,
    /// Host bytes covered (the literal's content, or all pieces).
    pub host_range: TextRange,
    /// The injected text: escapes decoded, interpolations as `?`.
    pub text: String,
    pub map: OffsetMap,
    pub reason: InjectionReason,
}

impl Injection {
    /// Whether it sits in a string literal (not a block).
    pub fn in_string(&self) -> bool {
        self.reason != InjectionReason::Block
    }

    /// Host range of an injected range.
    pub fn host(&self, r: TextRange) -> TextRange {
        self.map.host_range(r)
    }
}

/// An injection with its own PSI (offsets relative to `injection.text`).
#[derive(Clone, Debug)]
pub struct InjectedPsi {
    pub injection: Injection,
    pub file: PsiFile,
}

/// The SQL language entry (a server-only language: no grammar, lexical
/// PSI and highlighting).
pub fn sql_language() -> Language {
    Language::detect(Path::new("x.sql"))
}

/// The language a `language=<id>` marker names, if `comment` has one.
pub fn marker_language(comment: &str) -> Option<Language> {
    let lower = comment.to_ascii_lowercase();
    let at = lower.find("language=")? + "language=".len();
    let id: String = lower[at..]
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '+' || *c == '#')
        .collect();
    let ext = match id.as_str() {
        "sql" | "mysql" | "postgresql" | "sqlite" => "sql",
        "html" | "xhtml" => "html",
        "css" => "css",
        "js" | "javascript" | "ecmascript" => "js",
        "ts" | "typescript" => "ts",
        "json" => "json",
        "xml" => "xml",
        "yaml" | "yml" => "yaml",
        _ => return None,
    };
    let l = Language::detect(Path::new(&format!("x.{ext}")));
    (l != Language::PlainText).then_some(l)
}

/// Languages whose string literals may hold injections.
fn hosts_strings(host: Language) -> bool {
    !matches!(
        host,
        Language::PlainText
            | Language::Html
            | Language::Vue
            | Language::Svelte
            | Language::Css
            | Language::Scss
            | Language::Less
            | Language::Json
            | Language::Toml
            | Language::Markdown
    )
}

/// Every injection of `file` (parsed as `host`), in document order.
pub fn find_injections(file: &PsiFile, host: Language) -> Vec<Injection> {
    let mut out = Vec::new();
    if matches!(host, Language::Html | Language::Vue | Language::Svelte) {
        blocks(file, &mut out);
    }
    if daedalus_lang::syntax::is_php(host) {
        php_template(file, &mut out);
    }
    if hosts_strings(host) {
        strings(file, host, &mut out);
    }
    out.sort_by_key(|i| i.host_range.start);
    out
}

/// The injection whose host range holds byte `offset`.
pub fn injection_at(file: &PsiFile, host: Language, offset: u32) -> Option<Injection> {
    find_injections(file, host)
        .into_iter()
        .find(|i| i.host_range.contains_inclusive(offset))
}

/// The nested PSI of an injection (a grammar's PSI when this build has
/// one for the language, else the lexical one).
pub fn parse_injection(injection: Injection) -> InjectedPsi {
    let file = daedalus_psi_parser::parse(injection.language, &injection.text);
    InjectedPsi { injection, file }
}

// ---- blocks ---------------------------------------------------------------

fn attr_value(file: &PsiFile, attr: PsiElement) -> Option<String> {
    file.descendants(attr).find_map(|d| match file.raw_kind(d) {
        "attribute_value" => Some(file.text_of(d).to_owned()),
        "quoted_attribute_value" if file.first_child(d).is_none() => {
            Some(file.text_of(d).trim_matches(['"', '\'']).to_owned())
        }
        _ => None,
    })
}

fn blocks(file: &PsiFile, out: &mut Vec<Injection>) {
    for e in file.elements() {
        let raw = file.raw_kind(e);
        if raw != "script_element" && raw != "style_element" {
            continue;
        }
        let (mut lang_attr, mut type_attr, mut content) = (None, None, None);
        for c in file.children(e) {
            match file.raw_kind(c) {
                "start_tag" => {
                    for a in file
                        .children(c)
                        .filter(|a| file.raw_kind(*a) == "attribute")
                    {
                        let name = file
                            .children(a)
                            .find(|n| file.raw_kind(*n) == "attribute_name")
                            .map(|n| file.text_of(n).to_ascii_lowercase());
                        match name.as_deref() {
                            Some("lang") => lang_attr = attr_value(file, a),
                            Some("type") => type_attr = attr_value(file, a),
                            _ => {}
                        }
                    }
                }
                "raw_text" => content = Some(c),
                _ => {}
            }
        }
        let (Some(content), Some(language)) = (
            content,
            daedalus_lang::syntax::block_language(raw, lang_attr.as_deref(), type_attr.as_deref()),
        ) else {
            continue;
        };
        let r = file.range(content);
        let mut map = OffsetMap::new();
        map.push(r, r.len(), SegmentKind::Verbatim);
        out.push(Injection {
            language,
            element: content,
            host_range: r,
            text: file.text_of(content).to_owned(),
            map,
            reason: InjectionReason::Block,
        });
    }
}

fn php_template(file: &PsiFile, out: &mut Vec<Injection>) {
    let pieces: Vec<PsiElement> = file
        .elements()
        .filter(|e| file.raw_kind(*e) == "text")
        .collect();
    let Some(&first) = pieces.first() else {
        return;
    };
    let mut text = String::new();
    let mut map = OffsetMap::new();
    for p in &pieces {
        let r = file.range(*p);
        text.push_str(file.text_of(*p));
        map.push(r, r.len(), SegmentKind::Verbatim);
    }
    let host_range = file.range(first).cover(file.range(*pieces.last().unwrap()));
    out.push(Injection {
        language: Language::Html,
        element: first,
        host_range,
        text,
        map,
        reason: InjectionReason::Block,
    });
}

// ---- strings --------------------------------------------------------------

/// Delimiters of a literal: the content range and how it escapes.
fn literal_content(file: &PsiFile, e: PsiElement, host: Language) -> Option<(TextRange, Escapes)> {
    let r = file.range(e);
    let s = file.text_of(e);
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && (b[i].is_ascii_alphabetic() || b[i] == b'@') {
        i += 1;
    }
    let prefix = &s[..i];
    let hashes = s[i..].bytes().take_while(|c| *c == b'#').count();
    i += hashes;
    let rest = &s[i..];
    let quote = if rest.starts_with("\"\"\"") || rest.starts_with("'''") {
        &rest[..3]
    } else if rest.starts_with(['"', '\'', '`']) {
        &rest[..1]
    } else {
        return None;
    };
    let start = i + quote.len();
    let close = format!("{quote}{}", "#".repeat(hashes));
    let end = if s.len() >= start + close.len() && s.ends_with(&close) {
        s.len() - close.len()
    } else {
        s.len() // unterminated
    };
    if end < start {
        return None;
    }
    let raw_prefix = prefix.contains(['r', 'R']);
    let escapes = if raw_prefix
        || quote == "`" && host == Language::Go
        || quote == "\"\"\"" && host == Language::Kotlin
        || prefix == "@"
    {
        Escapes::None
    } else if quote == "'" && daedalus_lang::syntax::is_php(host) {
        Escapes::QuoteOnly(b'\'')
    } else {
        Escapes::Full
    };
    Some((
        TextRange::new(r.start + start as u32, r.start + end as u32),
        escapes,
    ))
}

/// Interpolations inside a literal (outermost only), sorted.
fn holes(file: &PsiFile, e: PsiElement, php: bool) -> Vec<TextRange> {
    let mut out: Vec<TextRange> = Vec::new();
    for d in file.descendants(e) {
        if d == e {
            continue;
        }
        let k = file.raw_kind(d);
        let hole = k.contains("interpolat")
            || k.contains("substitution")
            || php
                && (k == "variable_name"
                    || k == "dynamic_variable_name"
                    || k.ends_with("_expression"));
        let r = file.range(d);
        if hole && !out.last().is_some_and(|l| l.contains_range(r)) {
            out.push(r);
        }
    }
    out
}

/// The statement a literal belongs to: its highest ancestor below a
/// scope (block, function, file).
fn statement_of(file: &PsiFile, e: PsiElement) -> PsiElement {
    let mut s = e;
    while let Some(p) = file.parent(s) {
        if file.kind(p).is_scope() {
            break;
        }
        s = p;
    }
    s
}

fn strings(file: &PsiFile, host: Language, out: &mut Vec<Injection>) {
    let php = daedalus_lang::syntax::is_php(host);
    // `language=` markers by the line they end on.
    let markers: Vec<(usize, u32, Language)> = file
        .elements()
        .filter(|e| file.kind(*e) == PsiKind::Comment)
        .filter_map(|c| {
            let l = marker_language(file.text_of(c))?;
            let r = file.range(c);
            Some((file.line_of(r.end.saturating_sub(1)), r.end, l))
        })
        .collect();
    for e in file.elements() {
        if file.kind(e) != PsiKind::StringLiteral
            || file
                .ancestors(e)
                .any(|a| file.kind(a) == PsiKind::StringLiteral)
        {
            continue;
        }
        let Some((content, escapes)) = literal_content(file, e, host) else {
            continue;
        };
        let mut text = String::new();
        let mut map = OffsetMap::new();
        let hs = holes(file, e, php);
        map::decode(file.text(), content, escapes, &hs, "?", &mut text, &mut map);
        let lit_line = file.line_of(file.range(e).start);
        let stmt_line = file.line_of(file.range(statement_of(file, e)).start);
        let marker = markers
            .iter()
            .find(|(line, end, _)| {
                (*line + 1 == stmt_line || *line + 1 == lit_line)
                    || (*line == lit_line && *end <= file.range(e).start)
            })
            .map(|m| m.2);
        let (language, reason) = match marker {
            Some(l) => (l, InjectionReason::Marker),
            None if sql::looks_like_sql(&text) => (sql_language(), InjectionReason::Heuristic),
            None => continue,
        };
        out.push(Injection {
            language,
            element: e,
            host_range: content,
            text,
            map,
            reason,
        });
    }
}

// ---- highlighting ---------------------------------------------------------

/// Highlight classes of `text` in `language`, one per byte: the grammar's
/// queries when this build has one, else the lexical highlighter. Behind
/// the edition gate like every highlighter (`None` outside the edition).
pub fn highlight_text(language: Language, text: &str) -> Option<Vec<Highlight>> {
    let mut buf = TextBuffer::from_text(text);
    let n = buf.len_lines();
    let lines = if let Some(s) = daedalus_lang::syntax::Syntax::new(language, &mut buf) {
        s.highlight_lines(&buf, 0..n)
    } else {
        daedalus_lang::lexical::Lexer::new(language, &buf)?.highlight_lines(&buf, 0..n)
    };
    let mut out: Vec<Highlight> = lines.into_iter().flatten().collect();
    out.resize(text.len(), Highlight::Plain);
    Some(out)
}

/// The injection's colours as host byte ranges (non-plain runs only).
pub fn highlights(injection: &Injection) -> Vec<(TextRange, Highlight)> {
    let Some(hl) = highlight_text(injection.language, &injection.text) else {
        return Vec::new();
    };
    let mut out: Vec<(TextRange, Highlight)> = Vec::new();
    for s in injection.map.segments() {
        let (a, z) = (s.injected.start as usize, s.injected.end as usize);
        match s.kind {
            SegmentKind::Hole => {}
            SegmentKind::Escape => {
                if let Some(&h) = hl.get(a)
                    && h != Highlight::Plain
                {
                    out.push((s.host, h));
                }
            }
            SegmentKind::Verbatim => {
                let mut i = a;
                while i < z {
                    let h = hl.get(i).copied().unwrap_or_default();
                    let mut j = i + 1;
                    while j < z && hl.get(j).copied().unwrap_or_default() == h {
                        j += 1;
                    }
                    if h != Highlight::Plain {
                        let off = s.host.start - s.injected.start;
                        out.push((TextRange::new(i as u32 + off, j as u32 + off), h));
                    }
                    i = j;
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
