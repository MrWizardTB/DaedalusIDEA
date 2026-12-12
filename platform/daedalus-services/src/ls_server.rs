//! `daedalus-ls`: Daedalus LS 2.0, the language server bundled with every
//! edition and the only one used by default: nothing to install.
//!
//! For every language of the edition: document and workspace symbols and
//! folding (tree-sitter outline, else a lexical fallback), completion
//! (locals in scope from PSI, the project's declarations, members after
//! `.` / `::` of a resolved type, keywords, builtins and snippets from the
//! compiled-in tables in `daedalus_lang::stdlib`), go to definition,
//! references and rename (PSI scopes first, then spelling across the
//! project, skipping same-named locals), hover with the declaration line
//! and its doc comment, parameter info, highlights, formatting (indent
//! rules in `daedalus_lang::format`) and diagnostics (syntax errors, PSI
//! inspections for other clients, TODO / FIXME hints). It serves only this
//! edition's languages; others are plain text to it.
//!
//! Transport: LSP over stdio, `Content-Length` framed ([`crate::lsp`]).

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::Language;
use crate::buffer::TextBuffer;
use crate::intellisense::{self, ItemKind};
use crate::ls_nav::{self, Workspace};
use crate::lsp::{Decoder, encode, path_to_uri, uri_to_path};
use crate::outline::{self, MemberKind};
use crate::syntax::Syntax;

pub const NAME: &str = "Daedalus LS";

use daedalus_lang::stdlib::{self, BuiltinKind};
use daedalus_psi_core::{PsiFile, PsiKind, PsiScope};

/// Largest document the server keeps (bigger ones get no features).
const MAX_DOC: usize = 16 << 20;
/// A whole-word hit: (uri, line, UTF-16 start, end).
type Hit = (String, usize, usize, usize);
/// A file navigation reads: (uri, language, text, declarations).
type Source = (String, Language, std::sync::Arc<String>, Vec<ls_nav::Decl>);

/// Most locations one reference search or rename returns.
const MAX_HITS: usize = 5000;
/// Syntax errors reported per file.
const MAX_SYNTAX_ERRORS: usize = 50;

struct Doc {
    language: Language,
    text: String,
    /// PSI of `text`, built on first use.
    psi: std::cell::OnceCell<Arc<PsiFile>>,
}

impl Doc {
    fn new(language: Language, text: &str) -> Self {
        Self {
            language,
            text: text.to_owned(),
            psi: std::cell::OnceCell::new(),
        }
    }

    fn psi(&self) -> Arc<PsiFile> {
        self.psi
            .get_or_init(|| Arc::new(daedalus_psi_parser::parse(self.language, &self.text)))
            .clone()
    }
}

/// Server state: open documents and the shutdown handshake.
#[derive(Default)]
pub struct Server {
    docs: HashMap<String, Doc>,
    workspace: Workspace,
    shut_down: bool,
    /// Exit code once `exit` arrived.
    exit: Option<i32>,
    /// The project's declarations for completion: family, when, list.
    decl_cache: Option<(Language, Instant, ProjectDecls)>,
    /// The client is the Daedalus IDE, which runs the PSI inspections
    /// itself: they are not published twice.
    daedalus_client: bool,
}

/// Every declaration of the project with its file's URI.
type ProjectDecls = Arc<Vec<(String, ls_nav::Decl)>>;

/// How long completion reuses the project's declarations.
const DECL_CACHE_TTL: Duration = Duration::from_secs(4);

impl Server {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Some(code)` after the client sent `exit`.
    pub fn exit_code(&self) -> Option<i32> {
        self.exit
    }

    /// Handle one message; returns the messages to send back.
    pub fn handle(&mut self, msg: &Value) -> Vec<Value> {
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let id = msg.get("id").cloned();
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let Some(id) = id else {
            return self.notification(method, &params);
        };
        if self.shut_down && method != "exit" {
            return vec![error(id, -32600, "server is shut down")];
        }
        let result = match method {
            "initialize" => {
                self.workspace.set_root(root_of(&params));
                self.daedalus_client = params
                    .pointer("/clientInfo/name")
                    .and_then(Value::as_str)
                    .is_some_and(|n| n.starts_with("Daedalus"));
                Ok(initialize_result())
            }
            "shutdown" => {
                self.shut_down = true;
                Ok(Value::Null)
            }
            "textDocument/documentSymbol" => Ok(self.symbols(&params)),
            "textDocument/foldingRange" => Ok(self.folding(&params)),
            "textDocument/completion" => Ok(self.completion(&params)),
            "textDocument/definition" => Ok(self.definition(&params)),
            "textDocument/hover" => Ok(self.hover(&params)),
            "textDocument/references" => Ok(self.references(&params)),
            "textDocument/prepareRename" => Ok(self.prepare_rename(&params)),
            "textDocument/rename" => self.rename(&params),
            "textDocument/signatureHelp" => Ok(self.signature_help(&params)),
            "textDocument/documentHighlight" => Ok(self.highlights(&params)),
            "workspace/symbol" => Ok(self.workspace_symbols(&params)),
            "textDocument/formatting" => Ok(self.formatting(&params)),
            _ if method.starts_with("$/") || method.is_empty() => return Vec::new(),
            _ => Err((-32601, format!("{method} is not supported"))),
        };
        vec![match result {
            Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
            Err((code, m)) => error(id, code, &m),
        }]
    }

    fn notification(&mut self, method: &str, params: &Value) -> Vec<Value> {
        let uri = params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        match method {
            "exit" => {
                self.exit = Some(if self.shut_down { 0 } else { 1 });
                Vec::new()
            }
            "textDocument/didOpen" => {
                let text = params
                    .pointer("/textDocument/text")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                self.set_text(&uri, text)
            }
            "textDocument/didChange" => {
                // Full sync: the last change holds the whole text.
                let text = params
                    .get("contentChanges")
                    .and_then(Value::as_array)
                    .and_then(|c| c.last())
                    .and_then(|c| c.get("text"))
                    .and_then(Value::as_str);
                match text {
                    Some(t) => self.set_text(&uri, t),
                    None => Vec::new(),
                }
            }
            "textDocument/didClose" => {
                self.docs.remove(&uri);
                vec![publish(&uri, Vec::new())]
            }
            _ => Vec::new(),
        }
    }

    fn set_text(&mut self, uri: &str, text: &str) -> Vec<Value> {
        if uri.is_empty() {
            return Vec::new();
        }
        if text.len() > MAX_DOC {
            self.docs.remove(uri);
            return vec![publish(uri, Vec::new())];
        }
        let language = uri_to_path(uri).map_or(Language::PlainText, |p| Language::from_path(&p));
        let mut diags = syntax_diagnostics(language, text);
        let doc = Doc::new(language, text);
        if !self.daedalus_client && crate::edition::allows(language) {
            diags.extend(inspection_diagnostics(&doc));
        }
        diags.extend(todo_hints(text));
        self.docs.insert(uri.to_owned(), doc);
        vec![publish(uri, diags)]
    }

    fn doc(&self, params: &Value) -> Option<&Doc> {
        let uri = params.pointer("/textDocument/uri")?.as_str()?;
        self.docs.get(uri)
    }

    fn members(&self, params: &Value) -> Vec<outline::Member> {
        let Some(doc) = self.doc(params) else {
            return Vec::new();
        };
        let mut buffer = TextBuffer::from_text(&doc.text);
        match Syntax::new(doc.language, &mut buffer) {
            Some(syntax) => outline::members(doc.language, &syntax, buffer.rope()),
            None => Vec::new(),
        }
    }

    fn symbols(&self, params: &Value) -> Value {
        let list: Vec<Value> = self
            .members(params)
            .into_iter()
            .map(|m| {
                let kind = match m.kind {
                    MemberKind::Class => 5,
                    MemberKind::Function => 12,
                    MemberKind::Field => 8,
                };
                let range = json!({
                    "start": {"line": m.line, "character": 0},
                    "end": {"line": m.end_line, "character": 0},
                });
                json!({
                    "name": m.name,
                    "detail": m.detail,
                    "kind": kind,
                    "range": range,
                    "selectionRange": range,
                })
            })
            .collect();
        Value::Array(list)
    }

    fn folding(&self, params: &Value) -> Value {
        let list: Vec<Value> = self
            .members(params)
            .into_iter()
            .filter(|m| m.end_line > m.line)
            .map(|m| json!({"startLine": m.line, "endLine": m.end_line}))
            .collect();
        Value::Array(list)
    }

    /// The identifier at the request's position, with its document.
    fn word(&self, params: &Value) -> Option<(&Doc, String, usize, usize, usize)> {
        let doc = self.doc(params)?;
        let line = params.pointer("/position/line")?.as_u64()? as usize;
        let ch = params.pointer("/position/character")?.as_u64()? as usize;
        let (w, s, e) = ls_nav::word_at(&doc.text, line, ch)?;
        Some((doc, w, line, s, e))
    }

    /// Every source of the document's family: open documents (unsaved
    /// text wins) and the project's files, as (uri, language, text, decls).
    fn sources(&mut self, family: Language) -> Vec<Source> {
        let mut out = Vec::new();
        let mut open_paths = Vec::new();
        for (uri, d) in &self.docs {
            if d.language.server_family() != family {
                continue;
            }
            if let Some(p) = uri_to_path(uri) {
                open_paths.push(p);
            }
            out.push((
                uri.clone(),
                d.language,
                std::sync::Arc::new(d.text.clone()),
                ls_nav::decls(d.language, &d.text),
            ));
        }
        for f in self.workspace.files(family) {
            if open_paths.contains(&f.path) {
                continue;
            }
            out.push((path_to_uri(&f.path), f.language, f.text, (*f.decls).clone()));
        }
        out
    }

    /// The text of an open document, else the file on disk.
    fn text_of(&self, uri: &str) -> Option<String> {
        if let Some(d) = self.docs.get(uri) {
            return Some(d.text.clone());
        }
        let path = uri_to_path(uri)?;
        if std::fs::metadata(&path).ok()?.len() > MAX_DOC as u64 {
            return None;
        }
        std::fs::read_to_string(path).ok()
    }

    fn uri_of(params: &Value) -> String {
        params
            .pointer("/textDocument/uri")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned()
    }

    /// Declarations named like the word under the caret: this file's
    /// first, then the rest of the project.
    fn find_decls(&mut self, params: &Value) -> Vec<(String, ls_nav::Decl)> {
        let Some((doc, word, ..)) = self.word(params) else {
            return Vec::new();
        };
        if intellisense::keywords(doc.language).contains(&word.as_str()) {
            return Vec::new();
        }
        let family = doc.language.server_family();
        let here = Self::uri_of(params);
        let mut hits: Vec<(String, ls_nav::Decl)> = Vec::new();
        for (uri, _, _, decls) in self.sources(family) {
            for d in decls.into_iter().filter(|d| d.name == word) {
                hits.push((uri.clone(), d));
            }
        }
        hits.sort_by_key(|(u, d)| (u != &here, u.clone(), d.line));
        hits.truncate(50);
        hits
    }

    /// The PSI element the name under the caret resolves to in its own
    /// file (parameters, locals, this file's declarations), as the byte
    /// range of its name and whether it is a binding (parameter / local).
    fn psi_target(&self, params: &Value) -> Option<(daedalus_psi_core::TextRange, bool)> {
        let doc = self.doc(params)?;
        let at = byte_of(&doc.text, pos(params, "line"), pos(params, "character"))?;
        let file = doc.psi();
        let ident = file.identifier_at(at as u32)?;
        let t = daedalus_psi_resolve::resolve_local(&file, ident)?;
        let binding = file.kind(t) == PsiKind::Identifier;
        Some((file.name_range(t).unwrap_or_else(|| file.range(t)), binding))
    }

    fn definition(&mut self, params: &Value) -> Value {
        // PSI scopes first: parameters, locals and this file's declarations.
        if let Some((r, _)) = self.psi_target(params)
            && let Some(doc) = self.doc(params)
        {
            let (l, s) = pos_of(&doc.text, r.start as usize);
            let (_, e) = pos_of(&doc.text, r.end as usize);
            return json!([location(&Self::uri_of(params), l, s, e)]);
        }
        if let Some((doc, word, line, start, _)) = self.word(params)
            && let Some((_, (l, c))) = ls_nav::local_scope(doc.language, &doc.text, line, start)
        {
            let uri = Self::uri_of(params);
            return json!([location(&uri, l, c, c + ls_nav::utf16_len(&word))]);
        }
        let list: Vec<Value> = self
            .find_decls(params)
            .into_iter()
            .map(|(uri, d)| location(&uri, d.line, d.col, d.col + ls_nav::utf16_len(&d.name)))
            .collect();
        Value::Array(list)
    }

    fn hover(&mut self, params: &Value) -> Value {
        if let Some((doc, _, line, start, _)) = self.word(params)
            && let Some((_, (l, _))) = ls_nav::local_scope(doc.language, &doc.text, line, start)
        {
            let lang = doc.language.display_name().to_lowercase();
            let decl = doc.text.lines().nth(l).unwrap_or("").trim();
            return json!({
                "contents": {
                    "kind": "markdown",
                    "value": format!("```{lang}\n{decl}\n```\n\nlocal · line {}", l + 1),
                }
            });
        }
        let Some((first_uri, d)) = self.find_decls(params).into_iter().next() else {
            return self.builtin_hover(params);
        };
        let lang = self
            .doc(params)
            .map_or("", |doc| doc.language.display_name())
            .to_lowercase();
        let kind = match d.kind {
            MemberKind::Class => "type",
            MemberKind::Function => "function",
            MemberKind::Field => "field",
        };
        let sig = if d.detail.is_empty() {
            d.name.clone()
        } else {
            d.detail.clone()
        };
        let file = uri_to_path(&first_uri)
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default();
        let docs = self
            .text_of(&first_uri)
            .map(|t| ls_nav::doc_comment(&t, d.line))
            .filter(|d| !d.is_empty())
            .map(|d| format!("{d}\n\n"))
            .unwrap_or_default();
        json!({
            "contents": {
                "kind": "markdown",
                "value": format!("```{lang}\n{sig}\n```\n\n{docs}{kind} · {file}:{}", d.line + 1),
            }
        })
    }

    /// Whole-word occurrences of the word under the caret in every file
    /// of the family, as (uri, line, start, end).
    fn occurrences(&mut self, params: &Value) -> Option<(String, Vec<Hit>)> {
        let (doc, word, line, start, _) = self.word(params)?;
        if intellisense::keywords(doc.language).contains(&word.as_str()) {
            return None;
        }
        let language = doc.language;
        // A parameter or local: only its function in this file.
        if let Some((range, _)) = ls_nav::local_scope(language, &doc.text, line, start) {
            let here = Self::uri_of(params);
            let hits = ls_nav::code_occurrences(language, &doc.text, &word, MAX_HITS, Some(range))
                .into_iter()
                .map(|(l, s, e)| (here.clone(), l, s, e))
                .collect();
            return Some((word, hits));
        }
        let mut out = Vec::new();
        for (uri, lang, text, _) in self.sources(language.server_family()) {
            // Parse only files that mention the name at all.
            if !text.contains(word.as_str()) {
                continue;
            }
            let left = MAX_HITS - out.len();
            for (l, s, e) in ls_nav::code_occurrences(lang, &text, &word, left, None) {
                out.push((uri.clone(), l, s, e));
            }
            if out.len() >= MAX_HITS {
                break;
            }
        }
        Some((word, out))
    }

    /// Uses of the parameter or local under the caret, from PSI.
    fn psi_local_hits(&self, params: &Value) -> Option<Vec<Hit>> {
        let (r, binding) = self.psi_target(params)?;
        if !binding {
            return None;
        }
        let doc = self.doc(params)?;
        let file = doc.psi();
        let target = file.identifier_at(r.start)?;
        let uri = Self::uri_of(params);
        let hits = daedalus_psi_resolve::find_usages(&file, target)
            .into_iter()
            .map(|u| {
                let (l, s) = pos_of(&doc.text, u.range.start as usize);
                let (_, e) = pos_of(&doc.text, u.range.end as usize);
                (uri.clone(), l, s, e)
            })
            .collect::<Vec<_>>();
        (!hits.is_empty()).then_some(hits)
    }

    fn references(&mut self, params: &Value) -> Value {
        if let Some(hits) = self.psi_local_hits(params) {
            return Value::Array(
                hits.into_iter()
                    .map(|(uri, l, s, e)| location(&uri, l, s, e))
                    .collect(),
            );
        }
        let Some((_, hits)) = self.occurrences(params) else {
            return json!([]);
        };
        Value::Array(
            hits.into_iter()
                .map(|(uri, l, s, e)| location(&uri, l, s, e))
                .collect(),
        )
    }

    fn prepare_rename(&self, params: &Value) -> Value {
        match self.word(params) {
            Some((doc, w, line, s, e))
                if !intellisense::keywords(doc.language).contains(&w.as_str()) =>
            {
                json!({
                    "range": {"start": {"line": line, "character": s}, "end": {"line": line, "character": e}},
                    "placeholder": w,
                })
            }
            _ => Value::Null,
        }
    }

    fn rename(&mut self, params: &Value) -> Result<Value, (i64, String)> {
        let new_name = params
            .get("newName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let language = self
            .doc(params)
            .map(|d| d.language)
            .ok_or((-32602, "document is not open".to_owned()))?;
        if !ls_nav::valid_identifier(language, &new_name) {
            return Err((-32602, format!("{new_name:?} is not a valid name")));
        }
        let Some((text, word, line, start)) = self
            .word(params)
            .map(|(d, w, l, s, _)| (d.text.clone(), w, l, s))
        else {
            return Err((-32602, "nothing to rename here".to_owned()));
        };
        if intellisense::keywords(language).contains(&word.as_str()) {
            return Err((-32602, "nothing to rename here".to_owned()));
        }
        let here = Self::uri_of(params);
        // A parameter or local: PSI's uses, else its function's spelling.
        let local = ls_nav::local_scope(language, &text, line, start).map(|(range, _)| {
            ls_nav::code_occurrences(language, &text, &word, MAX_HITS, Some(range))
                .into_iter()
                .map(|(l, s, e)| (here.clone(), l, s, e))
                .collect::<Vec<Hit>>()
        });
        let hits: Vec<Hit> = match self.psi_local_hits(params).or(local) {
            Some(h) => h,
            // A wider name: every use by spelling across the project,
            // skipping same-named parameters and locals of other functions
            // (heuristic, like the IDE's rename preview).
            None => self.spelling_hits(language, &word),
        };
        if hits.len() >= MAX_HITS {
            return Err((-32603, "too many occurrences to rename safely".to_owned()));
        }
        let mut changes: serde_json::Map<String, Value> = serde_json::Map::new();
        for (uri, l, s, e) in hits {
            let edit = json!({
                "range": {"start": {"line": l, "character": s}, "end": {"line": l, "character": e}},
                "newText": new_name,
            });
            match changes.get_mut(&uri) {
                Some(Value::Array(v)) => v.push(edit),
                _ => {
                    changes.insert(uri, json!([edit]));
                }
            }
        }
        Ok(json!({"changes": changes}))
    }

    /// Every use of `word` by spelling in the family's files, without the
    /// same-named parameters and locals of functions.
    fn spelling_hits(&mut self, language: Language, word: &str) -> Vec<Hit> {
        let mut out = Vec::new();
        for (uri, lang, text, _) in self.sources(language.server_family()) {
            if !text.contains(word) {
                continue;
            }
            let left = MAX_HITS - out.len();
            for (l, s, e) in ls_nav::code_occurrences(lang, &text, word, left, None) {
                if ls_nav::local_scope(lang, &text, l, s).is_none() {
                    out.push((uri.clone(), l, s, e));
                }
            }
            if out.len() >= MAX_HITS {
                break;
            }
        }
        out
    }

    /// Hover for a standard-library or builtin name.
    fn builtin_hover(&self, params: &Value) -> Value {
        let Some((doc, word, ..)) = self.word(params) else {
            return Value::Null;
        };
        let Some(b) = builtin_at(doc, &word, params) else {
            return Value::Null;
        };
        let lang = doc.language.display_name().to_lowercase();
        let sig = if b.signature.is_empty() {
            b.name.to_owned()
        } else {
            b.signature.clone()
        };
        let what = match b.kind {
            BuiltinKind::Keyword => "keyword",
            BuiltinKind::Function => "builtin function",
            BuiltinKind::Type => "builtin type",
            BuiltinKind::Constant => "builtin constant",
            BuiltinKind::Module => "standard module",
            BuiltinKind::Snippet => "snippet",
        };
        let docs = if b.doc.is_empty() {
            String::new()
        } else {
            format!("{}\n\n", b.doc)
        };
        json!({
            "contents": {
                "kind": "markdown",
                "value": format!("```{lang}\n{sig}\n```\n\n{docs}{what}"),
            }
        })
    }

    /// Reformat File: the indent rules of `daedalus_lang::format`, as one
    /// edit of the whole document (none when nothing changes).
    fn formatting(&self, params: &Value) -> Value {
        let Some(doc) = self.doc(params) else {
            return Value::Null;
        };
        if !crate::edition::allows(doc.language) {
            return json!([]);
        }
        let size = params
            .pointer("/options/tabSize")
            .and_then(Value::as_u64)
            .unwrap_or(4)
            .clamp(1, 16) as usize;
        let spaces = params
            .pointer("/options/insertSpaces")
            .and_then(Value::as_bool)
            .unwrap_or(true);
        let unit = if spaces {
            " ".repeat(size)
        } else {
            "\t".to_owned()
        };
        let new = daedalus_lang::format::reindent(doc.language, &doc.text, &unit);
        if new == doc.text {
            return json!([]);
        }
        let (l, c) = pos_of(&doc.text, doc.text.len());
        json!([{
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": l, "character": c}},
            "newText": new,
        }])
    }

    /// Parameter info: the declaration of the function whose call the
    /// caret is in, with the argument the caret is in marked.
    fn signature_help(&mut self, params: &Value) -> Value {
        let Some(doc) = self.doc(params) else {
            return Value::Null;
        };
        let pos = |k: &str| {
            params
                .pointer(&format!("/position/{k}"))
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize
        };
        let Some((name, mut active, method)) =
            ls_nav::call_at(&doc.text, pos("line"), pos("character"))
        else {
            return Value::Null;
        };
        let language = doc.language;
        if intellisense::keywords(language).contains(&name.as_str()) {
            return Value::Null;
        }
        let here = Self::uri_of(params);
        let mut found: Vec<(bool, String)> = Vec::new();
        for (uri, _, _, decls) in self.sources(language.server_family()) {
            for d in decls {
                if d.name == name && d.kind == MemberKind::Function && d.detail.contains('(') {
                    found.push((uri != here, d.detail));
                }
            }
        }
        found.sort();
        if found.is_empty()
            && let Some(b) = stdlib::find(language, &name)
                .or_else(|| {
                    // `Enum.map(` / `table.insert(`: the qualified entry.
                    stdlib::table(language).iter().find(|b| {
                        b.kind == BuiltinKind::Function
                            && b.name.rsplit(['.', ':']).next() == Some(name.as_str())
                    })
                })
                .filter(|b| b.signature.contains('('))
        {
            found.push((true, b.signature.clone()));
        }
        let Some((_, label)) = found.into_iter().next() else {
            return Value::Null;
        };
        let mut ranges = ls_nav::param_ranges(&label);
        // `x.walk(a)` passes `self` / `this` implicitly.
        let first = ranges.first().map(|&(s, e)| {
            let units: Vec<u16> = label.encode_utf16().collect();
            String::from_utf16_lossy(&units[s..e])
        });
        if method
            && first.as_deref().is_some_and(|p| {
                let p = p.trim_start_matches('&').trim_start_matches("mut ");
                p == "self" || p == "cls" || p.starts_with("self:") || p.starts_with("self ")
            })
        {
            ranges.remove(0);
        }
        if ranges.is_empty() {
            active = 0;
        }
        let parameters: Vec<Value> = ranges
            .iter()
            .map(|&(s, e)| json!({"label": [s, e]}))
            .collect();
        json!({
            "signatures": [{"label": label, "parameters": parameters}],
            "activeSignature": 0,
            "activeParameter": active.min(ranges.len().saturating_sub(1)),
        })
    }

    /// Every use of the name under the caret in this document.
    fn highlights(&self, params: &Value) -> Value {
        let Some((doc, word, ..)) = self.word(params) else {
            return json!([]);
        };
        if intellisense::keywords(doc.language).contains(&word.as_str()) {
            return json!([]);
        }
        let pos = |k: &str| {
            params
                .pointer(&format!("/position/{k}"))
                .and_then(Value::as_u64)
                .unwrap_or(0) as usize
        };
        let scope = ls_nav::local_scope(doc.language, &doc.text, pos("line"), pos("character"))
            .map(|r| r.0);
        Value::Array(
            ls_nav::code_occurrences(doc.language, &doc.text, &word, 2000, scope)
                .into_iter()
                .map(|(l, s, e)| {
                    json!({
                        "range": {"start": {"line": l, "character": s}, "end": {"line": l, "character": e}},
                        "kind": 1,
                    })
                })
                .collect(),
        )
    }

    /// Declarations in the project whose name contains the query's
    /// letters in order (ignoring case), for the open documents' languages.
    fn workspace_symbols(&mut self, params: &Value) -> Value {
        let query: Vec<char> = params
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or("")
            .chars()
            .filter(|c| !c.is_whitespace())
            .flat_map(char::to_lowercase)
            .collect();
        let mut families: Vec<Language> = self
            .docs
            .values()
            .map(|d| d.language.server_family())
            .collect();
        families.sort_by_key(|l| l.display_name());
        families.dedup();
        let matches = |name: &str| {
            let mut q = query.iter().peekable();
            for c in name.chars().flat_map(char::to_lowercase) {
                if q.peek() == Some(&&c) {
                    q.next();
                }
            }
            q.peek().is_none()
        };
        let mut out = Vec::new();
        'all: for family in families {
            for (uri, _, _, decls) in self.sources(family) {
                for d in decls.into_iter().filter(|d| matches(&d.name)) {
                    let kind = match d.kind {
                        MemberKind::Class => 5,
                        MemberKind::Function => 12,
                        MemberKind::Field => 8,
                    };
                    let end = d.col + ls_nav::utf16_len(&d.name);
                    out.push(json!({
                        "name": d.name,
                        "kind": kind,
                        "location": location(&uri, d.line, d.col, end),
                    }));
                    if out.len() >= 500 {
                        break 'all;
                    }
                }
            }
        }
        Value::Array(out)
    }

    /// Declarations of the project (cached for a few seconds, so typing
    /// does not rescan the folder on every key).
    fn project_decls(&mut self, family: Language) -> ProjectDecls {
        if let Some((f, at, list)) = &self.decl_cache
            && *f == family
            && at.elapsed() < DECL_CACHE_TTL
        {
            return list.clone();
        }
        let mut list = Vec::new();
        for (uri, _, _, decls) in self.sources(family) {
            list.extend(decls.into_iter().map(|d| (uri.clone(), d)));
        }
        let list = Arc::new(list);
        self.decl_cache = Some((family, Instant::now(), list.clone()));
        list
    }

    /// Completion: after `.` / `->` / `::` the project's methods and fields
    /// (the enclosing class's first after `self.` / `this.`); otherwise
    /// words of the file, keywords and the project's declarations, each
    /// with its signature.
    fn completion(&mut self, params: &Value) -> Value {
        let Some(doc) = self.doc(params) else {
            return json!([]);
        };
        let line = params
            .pointer("/position/line")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let character = params
            .pointer("/position/character")
            .and_then(Value::as_u64)
            .unwrap_or(0) as usize;
        let (language, text) = (doc.language, doc.text.clone());
        let typed = word_before(&text, line, character);
        let line_text = text.lines().nth(line).unwrap_or("");
        let upto: String = {
            let mut units = 0;
            line_text
                .chars()
                .take_while(|c| {
                    units += c.len_utf16();
                    units <= character
                })
                .collect()
        };
        let before = upto[..upto.len() - typed.len().min(upto.len())].trim_end();
        let member = before.ends_with('.') || before.ends_with("->") || before.ends_with("::");
        if before.ends_with(':') && !before.ends_with("::") && typed.is_empty() {
            return json!({"isIncomplete": false, "items": []});
        }
        let receiver: String = before
            .trim_end_matches(['.', '-', '>', ':'])
            .chars()
            .rev()
            .take_while(|c| intellisense::is_ident_char(*c))
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        let decls = self.project_decls(language.server_family());
        let mut seen = std::collections::HashSet::new();
        let mut items: Vec<Value> = Vec::new();
        let decl_item = |d: &ls_nav::Decl, sort: &str| {
            let kind = match d.kind {
                MemberKind::Class => 7,
                MemberKind::Function if member => 2,
                MemberKind::Function => 3,
                MemberKind::Field => 5,
            };
            json!({
                "label": d.name,
                "kind": kind,
                "detail": d.detail,
                "sortText": format!("{sort}{}", d.name),
            })
        };
        if member && let Some(class) = self.receiver_type(params, &receiver, line, &decls) {
            // `maze.` where `maze` is a `Maze`, or `Maze::`: its members.
            for m in self.class_members(language, &class) {
                if m.name.starts_with(typed.as_str()) && seen.insert(m.name.clone()) {
                    let kind = if m.kind == MemberKind::Field { 5 } else { 2 };
                    items.push(json!({
                        "label": m.name,
                        "kind": kind,
                        "detail": m.detail,
                        "sortText": format!("0{}", m.name),
                    }));
                }
            }
            if !items.is_empty() {
                return json!({"isIncomplete": false, "items": items});
            }
        }
        if member {
            // Qualified builtins: `table.` → insert, remove, …
            for b in stdlib::table(language) {
                if let Some(rest) = b
                    .name
                    .strip_prefix(receiver.as_str())
                    .and_then(|r| r.strip_prefix(['.', ':']))
                    && !receiver.is_empty()
                    && rest.starts_with(typed.as_str())
                    && seen.insert(rest.to_owned())
                {
                    items.push(builtin_item(b, rest, "2"));
                }
            }
            // `self.` / `this.`: the class the caret is in comes first.
            if matches!(receiver.as_str(), "self" | "this" | "Self" | "super") {
                let members = self.members(params);
                let class = members
                    .iter()
                    .filter(|m| m.kind == MemberKind::Class && m.line <= line && line <= m.end_line)
                    .max_by_key(|m| m.depth);
                if let Some(c) = class {
                    for m in members.iter().filter(|m| {
                        m.depth == c.depth + 1
                            && m.line > c.line
                            && m.end_line <= c.end_line
                            && m.kind != MemberKind::Class
                            && m.name.starts_with(typed.as_str())
                    }) {
                        if seen.insert(m.name.clone()) {
                            let kind = if m.kind == MemberKind::Field { 5 } else { 2 };
                            items.push(json!({
                                "label": m.name,
                                "kind": kind,
                                "detail": m.detail,
                                "sortText": format!("0{}", m.name),
                            }));
                        }
                    }
                }
            }
            for (_, d) in decls.iter() {
                let wanted = match d.kind {
                    MemberKind::Class => before.ends_with("::"),
                    _ => true,
                };
                if wanted && d.name.starts_with(typed.as_str()) && seen.insert(d.name.clone()) {
                    items.push(decl_item(d, "1"));
                }
                if items.len() >= 300 {
                    break;
                }
            }
            return json!({"isIncomplete": false, "items": items});
        }
        for (_, d) in decls.iter() {
            if d.kind != MemberKind::Field
                && !typed.is_empty()
                && d.name.starts_with(typed.as_str())
                && seen.insert(d.name.clone())
            {
                items.push(decl_item(d, "0"));
            }
            if items.len() >= 150 {
                break;
            }
        }
        // Parameters and locals visible at the caret (PSI scopes).
        if let Some(doc) = self.doc(params)
            && let Some(at) = byte_of(&doc.text, line, character)
        {
            let file = doc.psi();
            let at = at as u32;
            for scope in PsiScope::at(&file, at).chain() {
                for b in scope.bindings() {
                    let Some(name) = file.name(b) else { continue };
                    if file.range(b).end <= at.saturating_sub(typed.len() as u32)
                        && name.starts_with(typed.as_str())
                        && name != typed
                        && seen.insert(name.to_owned())
                    {
                        items.push(json!({
                            "label": name,
                            "kind": 6,
                            "detail": "local",
                            "sortText": format!("0{name}"),
                        }));
                    }
                }
            }
        }
        let local = intellisense::local_items(
            language,
            &text,
            &typed,
            &crate::index::ProjectIndex::default(),
        );
        for i in local
            .into_iter()
            .filter(|i| typed.is_empty() || i.label.starts_with(typed.as_str()))
        {
            if items.len() >= 300 {
                break;
            }
            if seen.insert(i.label.clone()) {
                let sort = if i.kind == ItemKind::Keyword {
                    "2"
                } else {
                    "1"
                };
                items.push(json!({
                    "label": i.label,
                    "kind": lsp_kind(i.kind),
                    "detail": i.detail,
                    "sortText": format!("{sort}{}", i.label),
                }));
            }
        }
        // Builtins and snippets of the language (compiled-in tables).
        if !typed.is_empty() {
            for b in stdlib::table(language) {
                if items.len() >= 400 {
                    break;
                }
                let label = b.name;
                if !label.starts_with(typed.as_str()) {
                    continue;
                }
                let key = if b.kind == BuiltinKind::Snippet {
                    format!("snippet {label}")
                } else {
                    label.to_owned()
                };
                if seen.insert(key) {
                    let sort = if b.kind == BuiltinKind::Snippet {
                        "4"
                    } else {
                        "3"
                    };
                    items.push(builtin_item(b, label, sort));
                }
            }
        }
        json!({"isIncomplete": false, "items": items})
    }

    /// The class `receiver` (before `.` / `::`) stands for: itself when it
    /// is a class of the project, else the project class named on the line
    /// that declares it (`let m = Maze::new()`, `Maze m = new Maze()`,
    /// `m: Maze`). `None` when it cannot be resolved.
    fn receiver_type(
        &self,
        params: &Value,
        receiver: &str,
        line: usize,
        decls: &ProjectDecls,
    ) -> Option<String> {
        if receiver.is_empty() || matches!(receiver, "self" | "this" | "Self" | "super") {
            return None;
        }
        let is_class = |n: &str| {
            decls
                .iter()
                .any(|(_, d)| d.kind == MemberKind::Class && d.name == n)
        };
        if is_class(receiver) {
            return Some(receiver.to_owned());
        }
        let doc = self.doc(params)?;
        // Where the receiver is bound: its local declaration, else the
        // nearest earlier line that assigns it.
        let col = doc
            .text
            .lines()
            .nth(line)
            .and_then(|l| ls_nav::find_word(l, receiver))
            .map(|b| utf16_len(&doc.text.lines().nth(line).unwrap_or("")[..b]));
        let decl_line = col
            .and_then(|c| ls_nav::local_scope(doc.language, &doc.text, line, c))
            .map(|(_, (l, _))| l)
            .or_else(|| {
                let lines: Vec<&str> = doc.text.lines().collect();
                (0..line.min(lines.len())).rev().find(|&i| {
                    ls_nav::find_word(lines[i], receiver).is_some()
                        && (lines[i].contains('=') || lines[i].contains(':'))
                })
            })?;
        let text = doc.text.lines().nth(decl_line)?;
        let after = &text[ls_nav::find_word(text, receiver).map_or(0, |b| b + receiver.len())..];
        let before = &text[..ls_nav::find_word(text, receiver).unwrap_or(0)];
        // Type written after the name (`m: Maze`, `m = Maze.new`), then before it.
        let words = |s: &str| -> Vec<String> {
            s.split(|c: char| !intellisense::is_ident_char(c))
                .filter(|w| !w.is_empty())
                .map(str::to_owned)
                .collect()
        };
        words(after)
            .into_iter()
            .chain(words(before).into_iter().rev())
            .find(|w| is_class(w))
    }

    /// The members one level inside the project class `class`.
    fn class_members(&mut self, language: Language, class: &str) -> Vec<outline::Member> {
        for (_, lang, text, decls) in self.sources(language.server_family()) {
            if !decls
                .iter()
                .any(|d| d.kind == MemberKind::Class && d.name == class)
            {
                continue;
            }
            let mut buffer = TextBuffer::from_text(&text);
            let Some(syntax) = Syntax::new(lang, &mut buffer) else {
                continue;
            };
            let members = outline::members(lang, &syntax, buffer.rope());
            let Some(c) = members
                .iter()
                .find(|m| m.kind == MemberKind::Class && m.name == class)
            else {
                continue;
            };
            let (depth, from, to) = (c.depth, c.line, c.end_line);
            let mut out: Vec<outline::Member> = members
                .iter()
                .filter(|m| {
                    m.depth == depth + 1
                        && m.line >= from
                        && m.end_line <= to
                        && m.kind != MemberKind::Class
                })
                .cloned()
                .collect();
            // Rust and Go: methods live in `impl Maze` blocks of the file.
            for imp in members
                .iter()
                .filter(|m| m.kind == MemberKind::Class && m.name == class && m.line != from)
            {
                out.extend(
                    members
                        .iter()
                        .filter(|m| {
                            m.depth == imp.depth + 1
                                && m.line > imp.line
                                && m.end_line <= imp.end_line
                                && m.kind != MemberKind::Class
                        })
                        .cloned(),
                );
            }
            return out;
        }
        Vec::new()
    }
}

/// A completion item for a builtin (`label` may be the unqualified part).
fn builtin_item(b: &stdlib::Builtin, label: &str, sort: &str) -> Value {
    let kind = match b.kind {
        BuiltinKind::Keyword => 14,
        BuiltinKind::Function => 3,
        BuiltinKind::Type => 7,
        BuiltinKind::Constant => 21,
        BuiltinKind::Module => 9,
        BuiltinKind::Snippet => 15,
    };
    let mut item = json!({
        "label": label,
        "kind": kind,
        "detail": if b.kind == BuiltinKind::Snippet { b.doc } else { b.signature.as_str() },
        "sortText": format!("{sort}{label}"),
    });
    if !b.doc.is_empty() && b.kind != BuiltinKind::Snippet {
        item["documentation"] = json!(b.doc);
    }
    if b.kind == BuiltinKind::Snippet {
        item["insertText"] = json!(b.signature);
        item["insertTextFormat"] = json!(2);
    }
    item
}

fn initialize_result() -> Value {
    json!({
        "capabilities": {
            "textDocumentSync": {"openClose": true, "change": 1},
            "documentSymbolProvider": true,
            "foldingRangeProvider": true,
            "completionProvider": {"resolveProvider": false, "triggerCharacters": [".", ":"]},
            "definitionProvider": true,
            "hoverProvider": true,
            "referencesProvider": true,
            "renameProvider": {"prepareProvider": true},
            "signatureHelpProvider": {"triggerCharacters": ["(", ","]},
            "documentHighlightProvider": true,
            "workspaceSymbolProvider": true,
            "documentFormattingProvider": true,
        },
        "serverInfo": {"name": NAME, "version": env!("CARGO_PKG_VERSION")},
    })
}

/// The workspace folder from `initialize` (`rootUri`, else the first
/// workspace folder).
fn root_of(params: &Value) -> Option<std::path::PathBuf> {
    params
        .get("rootUri")
        .and_then(Value::as_str)
        .or_else(|| {
            params
                .pointer("/workspaceFolders/0/uri")
                .and_then(Value::as_str)
        })
        .and_then(uri_to_path)
}

fn location(uri: &str, line: usize, start: usize, end: usize) -> Value {
    json!({
        "uri": uri,
        "range": {"start": {"line": line, "character": start}, "end": {"line": line, "character": end}},
    })
}

/// A position field of a request (`line` / `character`).
fn pos(params: &Value, key: &str) -> usize {
    params
        .pointer(&format!("/position/{key}"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize
}

/// Byte offset of (`line`, UTF-16 `character`) in `text`.
fn byte_of(text: &str, line: usize, character: usize) -> Option<usize> {
    let mut start = 0;
    for _ in 0..line {
        start += text[start..].find('\n')? + 1;
    }
    let l = &text[start..text[start..].find('\n').map_or(text.len(), |e| start + e)];
    let mut units = 0;
    for (i, c) in l.char_indices() {
        if units >= character {
            return Some(start + i);
        }
        units += c.len_utf16();
    }
    Some(start + l.len())
}

/// (line, UTF-16 column) of byte offset `byte` in `text`.
fn pos_of(text: &str, byte: usize) -> (usize, usize) {
    let byte = (0..=byte.min(text.len()))
        .rev()
        .find(|b| text.is_char_boundary(*b))
        .unwrap_or(0);
    let head = &text[..byte];
    let line = head.matches('\n').count();
    let start = head.rfind('\n').map_or(0, |i| i + 1);
    (line, utf16_len(&head[start..]))
}

/// The builtin named `word` (or the qualified one ending in it, such as
/// `table.insert` for `insert` after `table.`).
fn builtin_at(doc: &Doc, word: &str, params: &Value) -> Option<&'static stdlib::Builtin> {
    if let Some(b) = stdlib::find(doc.language, word) {
        return Some(b);
    }
    let line = doc.text.lines().nth(pos(params, "line"))?;
    let end = byte_of(line, 0, pos(params, "character")).unwrap_or(line.len());
    let tail = &line[end..];
    let word_end = end
        + tail
            .find(|c: char| !intellisense::is_ident_char(c))
            .unwrap_or(tail.len());
    let head = &line[..word_end];
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| intellisense::is_ident_char(*c) || *c == '.' || *c == ':' || *c == '@')
        .last()
        .map_or(word_end, |(i, _)| i);
    let qualified = &line[start..word_end];
    stdlib::find(doc.language, qualified)
}

/// PSI inspections (unused variables, unreachable code, …) as LSP
/// diagnostics with source `daedalus`.
fn inspection_diagnostics(doc: &Doc) -> Vec<Value> {
    if doc.text.len() > 2 << 20 {
        return Vec::new();
    }
    let file = doc.psi();
    daedalus_psi_inspections::run(&file, &doc.text)
        .into_iter()
        .take(200)
        .map(|p| {
            let (sl, sc) = pos_of(&doc.text, p.range.start as usize);
            let (el, ec) = pos_of(&doc.text, p.range.end as usize);
            let severity = match p.severity {
                daedalus_psi_inspections::Severity::Error => 1,
                daedalus_psi_inspections::Severity::Warning => 2,
                daedalus_psi_inspections::Severity::Info => 3,
            };
            json!({
                "range": {"start": {"line": sl, "character": sc}, "end": {"line": el, "character": ec}},
                "severity": severity,
                "source": "daedalus",
                "code": p.inspection,
                "message": p.message,
            })
        })
        .collect()
}

/// Parser errors as LSP errors (severity 1).
fn syntax_diagnostics(language: Language, text: &str) -> Vec<Value> {
    if !crate::edition::allows(language) {
        return Vec::new();
    }
    ls_nav::syntax_errors(language, text, MAX_SYNTAX_ERRORS)
        .into_iter()
        .map(|(line, s, e, message)| {
            json!({
                "range": {"start": {"line": line, "character": s}, "end": {"line": line, "character": e}},
                "severity": 1,
                "source": "daedalus",
                "message": message,
            })
        })
        .collect()
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn publish(uri: &str, diagnostics: Vec<Value>) -> Value {
    json!({
        "jsonrpc": "2.0",
        "method": "textDocument/publishDiagnostics",
        "params": {"uri": uri, "diagnostics": diagnostics},
    })
}

/// A hint on each TODO / FIXME / XXX marker (at most 500).
fn todo_hints(text: &str) -> Vec<Value> {
    const MARKERS: [&str; 3] = ["TODO", "FIXME", "XXX"];
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        for m in MARKERS {
            let Some(byte) = find_word(line, m) else {
                continue;
            };
            let start = utf16_len(&line[..byte]);
            let note = line[byte..].trim_end();
            out.push(json!({
                "range": {
                    "start": {"line": n, "character": start},
                    "end": {"line": n, "character": start + utf16_len(note)},
                },
                "severity": 4,
                "source": "daedalus",
                "message": note,
            }));
            break;
        }
        if out.len() >= 500 {
            break;
        }
    }
    out
}

use ls_nav::{find_word, utf16_len};

/// The identifier ending at (`line`, UTF-16 `character`).
fn word_before(text: &str, line: usize, character: usize) -> String {
    let Some(l) = text.lines().nth(line) else {
        return String::new();
    };
    let mut units = 0;
    let mut end = l.len();
    for (i, c) in l.char_indices() {
        if units >= character {
            end = i;
            break;
        }
        units += c.len_utf16();
    }
    let head = &l[..end];
    let start = head
        .char_indices()
        .rev()
        .take_while(|(_, c)| intellisense::is_ident_char(*c))
        .last()
        .map_or(end, |(i, _)| i);
    head[start..].to_owned()
}

fn lsp_kind(k: ItemKind) -> u8 {
    match k {
        ItemKind::Method => 2,
        ItemKind::Function => 3,
        ItemKind::Constructor => 4,
        ItemKind::Field => 5,
        ItemKind::Variable => 6,
        ItemKind::Class => 7,
        ItemKind::Interface => 8,
        ItemKind::Module => 9,
        ItemKind::Property => 10,
        ItemKind::Enum => 13,
        ItemKind::Keyword => 14,
        ItemKind::Snippet => 15,
        ItemKind::File => 17,
        ItemKind::EnumMember => 20,
        ItemKind::Constant => 21,
        ItemKind::Text => 1,
    }
}

/// Serve LSP on `input`/`output` until `exit` (or end of input). Returns
/// the exit code the process should use.
pub fn run(mut input: impl Read, mut output: impl Write) -> io::Result<i32> {
    let mut server = Server::new();
    let mut decoder = Decoder::default();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            return Ok(server.exit_code().unwrap_or(1));
        }
        decoder.push(&buf[..n]);
        while let Some(msg) = decoder.next_message() {
            let replies = match msg {
                Ok(m) => server.handle(&m),
                Err(e) => vec![error(Value::Null, -32700, &e)],
            };
            for r in replies {
                output.write_all(&encode(&r))?;
            }
            output.flush()?;
            if let Some(code) = server.exit_code() {
                return Ok(code);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(id: u64, method: &str, params: Value) -> Value {
        json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
    }

    fn note(method: &str, params: Value) -> Value {
        json!({"jsonrpc": "2.0", "method": method, "params": params})
    }

    #[test]
    fn full_session_over_stdio() {
        let uri = crate::lsp::path_to_uri(std::path::Path::new("/p/src/maze.rs"));
        let mut input = Vec::new();
        for m in [
            req(1, "initialize", json!({})),
            note("initialized", json!({})),
            note(
                "textDocument/didOpen",
                json!({"textDocument": {"uri": uri, "languageId": "rust", "version": 1,
                    "text": "struct Maze {\n    width: u32,\n}\n// TODO: carve\nfn solve() {}\n"}}),
            ),
            req(
                2,
                "textDocument/documentSymbol",
                json!({"textDocument": {"uri": uri}}),
            ),
            req(
                3,
                "textDocument/completion",
                json!({"textDocument": {"uri": uri}, "position": {"line": 4, "character": 2}}),
            ),
            req(4, "nope/unknown", json!({})),
            req(5, "shutdown", Value::Null),
            note("exit", Value::Null),
        ] {
            input.extend(encode(&m));
        }
        let mut out = Vec::new();
        let code = run(&input[..], &mut out).unwrap();
        assert_eq!(code, 0);
        let mut d = Decoder::default();
        d.push(&out);
        let msgs: Vec<Value> = std::iter::from_fn(|| d.next_message())
            .map(Result::unwrap)
            .collect();
        let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).unwrap();
        assert_eq!(by_id(1)["result"]["serverInfo"]["name"], NAME);
        let diags = msgs
            .iter()
            .find(|m| m["method"] == "textDocument/publishDiagnostics")
            .unwrap();
        assert_eq!(
            diags["params"]["diagnostics"][0]["range"]["start"]["line"],
            3
        );
        assert_eq!(by_id(4)["error"]["code"], -32601);
        if crate::syntax::has_grammar(Language::Rust) {
            let names: Vec<&str> = by_id(2)["result"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| s["name"].as_str().unwrap())
                .collect();
            assert!(
                names.contains(&"Maze") && names.contains(&"solve"),
                "{names:?}"
            );
        }
        // "fn" at line 4 col 2 → keyword completion starting with "fn".
        let items = by_id(3)["result"]["items"].as_array().unwrap();
        assert!(
            items
                .iter()
                .all(|i| i["label"].as_str().unwrap().starts_with("fn"))
        );
    }

    #[test]
    fn exit_without_shutdown_is_an_error_and_requests_after_shutdown_fail() {
        let mut s = Server::new();
        s.handle(&req(1, "shutdown", Value::Null));
        let r = s.handle(&req(2, "textDocument/completion", json!({})));
        assert_eq!(r[0]["error"]["code"], -32600);
        s.handle(&note("exit", Value::Null));
        assert_eq!(s.exit_code(), Some(0));
        let mut s = Server::new();
        s.handle(&note("exit", Value::Null));
        assert_eq!(s.exit_code(), Some(1));
    }

    #[test]
    fn helpers() {
        assert_eq!(word_before("let mazé = ma", 0, 13), "ma");
        assert_eq!(word_before("x", 5, 0), "");
        assert_eq!(find_word("TODOs and TODO", "TODO"), Some(10));
        assert!(todo_hints("// FIXME now\nok\n")[0]["message"] == "FIXME now");
        // Other editions' languages are plain text: no outline, no keywords.
        crate::edition::as_edition("java", || {
            let mut s = Server::new();
            let uri = crate::lsp::path_to_uri(std::path::Path::new("/p/a.cpp"));
            s.handle(&note(
                "textDocument/didOpen",
                json!({"textDocument": {"uri": uri, "text": "class A {};\n"}}),
            ));
            let r = s.handle(&req(
                1,
                "textDocument/documentSymbol",
                json!({"textDocument": {"uri": uri}}),
            ));
            assert_eq!(r[0]["result"], json!([]));
        });
    }

    #[test]
    fn navigation_across_project_files() {
        // A declaration in one file, a use in another; the first language
        // whose grammar this edition compiles in.
        let cases: [(Language, &str, &str, &str, &str); 8] = [
            (
                Language::Rust,
                "a.rs",
                "pub fn carve() {}\n",
                "b.rs",
                "fn main() { carve(); }\n",
            ),
            (
                Language::Java,
                "A.java",
                "class Maze { void carve() {} }\n",
                "B.java",
                "class B { void f() { new Maze().carve(); } }\n",
            ),
            (
                Language::Kotlin,
                "A.kt",
                "fun carve() {}\n",
                "B.kt",
                "fun f() { carve() }\n",
            ),
            (
                Language::Python,
                "a.py",
                "def carve():\n    pass\n",
                "b.py",
                "from a import carve\ncarve()\n",
            ),
            (
                Language::Go,
                "a.go",
                "package m\nfunc carve() {}\n",
                "b.go",
                "package m\nfunc f() { carve() }\n",
            ),
            (
                Language::Cpp,
                "a.cpp",
                "void carve() {}\n",
                "b.cpp",
                "void f() { carve(); }\n",
            ),
            (
                Language::C,
                "a.c",
                "void carve(void) {}\n",
                "b.c",
                "void f(void) { carve(); }\n",
            ),
            (
                Language::TypeScript,
                "a.ts",
                "export function carve() {}\n",
                "b.ts",
                "import { carve } from './a';\ncarve();\n",
            ),
        ];
        let Some((_, a_name, a_text, b_name, b_text)) =
            cases.into_iter().find(|c| crate::syntax::has_grammar(c.0))
        else {
            return;
        };
        let root = std::env::temp_dir().join(format!("daedalus-ls-nav-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(a_name), a_text).unwrap();
        std::fs::write(root.join(b_name), b_text).unwrap();
        let a_uri = crate::lsp::path_to_uri(&root.join(a_name));
        let b_uri = crate::lsp::path_to_uri(&root.join(b_name));
        let mut s = Server::new();
        s.handle(&req(
            1,
            "initialize",
            json!({"rootUri": crate::lsp::path_to_uri(&root)}),
        ));
        s.handle(&note(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": b_uri, "text": b_text}}),
        ));
        let (line, l) = b_text
            .lines()
            .enumerate()
            .filter(|(_, l)| l.contains("carve"))
            .last()
            .unwrap();
        let pos = json!({"textDocument": {"uri": b_uri}, "position": {"line": line, "character": l.rfind("carve").unwrap() + 1}});

        let def = &s.handle(&req(2, "textDocument/definition", pos.clone()))[0]["result"];
        assert_eq!(def[0]["uri"], json!(a_uri), "{def}");
        let hover = &s.handle(&req(3, "textDocument/hover", pos.clone()))[0]["result"];
        assert!(
            hover["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("carve"),
            "{hover}"
        );
        let refs = &s.handle(&req(4, "textDocument/references", pos.clone()))[0]["result"];
        let uris: Vec<&str> = refs
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["uri"].as_str().unwrap())
            .collect();
        assert!(
            uris.contains(&a_uri.as_str()) && uris.contains(&b_uri.as_str()),
            "{refs}"
        );

        let mut params = pos.clone();
        params["newName"] = json!("dig");
        // A name used across files: renamed by spelling in every file
        // (same-named locals of other functions are skipped).
        let out = &s.handle(&req(5, "textDocument/rename", params.clone()))[0];
        let changes = &out["result"]["changes"];
        assert!(
            changes[&a_uri].is_array() && changes[&b_uri].is_array(),
            "{out}"
        );
        let in_b = changes[&b_uri].as_array().unwrap().len();
        assert_eq!(in_b, b_text.matches("carve").count(), "{out}");
        // Not a name, or a keyword: refused.
        params["newName"] = json!("not valid");
        assert!(s.handle(&req(6, "textDocument/rename", params.clone()))[0]["error"].is_object());

        // Every use in this file is highlighted.
        let hl = &s.handle(&req(7, "textDocument/documentHighlight", pos.clone()))[0]["result"];
        let in_b = b_text.matches("carve").count();
        assert_eq!(hl.as_array().map(Vec::len), Some(in_b), "{hl}");
        // Go to Symbol finds the declaration in the other file by its letters.
        let sym = &s.handle(&req(8, "workspace/symbol", json!({"query": "CRV"})))[0]["result"];
        assert!(
            sym.as_array()
                .unwrap()
                .iter()
                .any(|x| x["name"] == "carve" && x["location"]["uri"] == json!(a_uri)),
            "{sym}"
        );
        // Parameter info inside the call's parentheses.
        let call = l.rfind("carve(").unwrap() + "carve(".len();
        let at =
            json!({"textDocument": {"uri": b_uri}, "position": {"line": line, "character": call}});
        let sig = &s.handle(&req(9, "textDocument/signatureHelp", at))[0]["result"];
        assert!(
            sig["signatures"][0]["label"]
                .as_str()
                .is_some_and(|l| l.contains("carve(")),
            "{sig}"
        );

        // A syntax error is reported on open.
        let out = s.handle(&note(
            "textDocument/didChange",
            json!({"textDocument": {"uri": b_uri}, "contentChanges": [{"text": format!("{b_text}}} }} (((")}]}),
        ));
        let diags = out[0]["params"]["diagnostics"].as_array().unwrap();
        assert!(diags.iter().any(|d| d["severity"] == 1), "{diags:?}");
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn smart_completion_hover_and_local_rename() {
        if !crate::syntax::has_grammar(Language::Rust) {
            return;
        }
        let root = std::env::temp_dir().join(format!("daedalus-ls-smart-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(
            root.join("lib.rs"),
            "/// Dig a tunnel.\npub fn carve(depth: usize) {}\n",
        )
        .unwrap();
        let text = "struct Maze { width: usize }\nimpl Maze {\n    fn grow(&self) {\n        self.\n    }\n}\nfn main() {\n    let n = 1;\n    let m = n + n; // n\n    car\n}\nfn other() {\n    let n = 2;\n}\n";
        let uri = crate::lsp::path_to_uri(&root.join("main.rs"));
        let mut s = Server::new();
        s.handle(&req(
            1,
            "initialize",
            json!({"rootUri": crate::lsp::path_to_uri(&root)}),
        ));
        s.handle(&note(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": uri, "text": text}}),
        ));
        let at = |line: usize, ch: usize| json!({"textDocument": {"uri": uri}, "position": {"line": line, "character": ch}});
        let labels = |r: &Value| -> Vec<String> {
            r["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| i["label"].as_str().unwrap().to_owned())
                .collect()
        };
        // After `self.`: methods of the project, the class's own first.
        let r = &s.handle(&req(2, "textDocument/completion", at(3, 13)))[0]["result"];
        let l = labels(r);
        assert!(l.contains(&"grow".to_owned()), "{l:?}");
        assert!(
            !l.contains(&"let".to_owned()),
            "no keywords after a dot: {l:?}"
        );
        // A function from another file, with its signature.
        let r = &s.handle(&req(3, "textDocument/completion", at(9, 7)))[0]["result"];
        let carve = r["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["label"] == "carve");
        assert!(
            carve.is_some_and(|c| c["detail"].as_str().unwrap().contains("depth")),
            "{r}"
        );
        // Hover shows the doc comment.
        let h = &s.handle(&req(4, "textDocument/hover", at(9, 5)))[0]["result"];
        let _ = h; // `car` is not a full name; ask on the declaration instead.
        let lib = crate::lsp::path_to_uri(&root.join("lib.rs"));
        s.handle(&note(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": lib, "text": "/// Dig a tunnel.\npub fn carve(depth: usize) {}\n"}}),
        ));
        let h = &s.handle(&req(
            5,
            "textDocument/hover",
            json!({"textDocument": {"uri": lib}, "position": {"line": 1, "character": 8}}),
        ))[0]["result"];
        assert!(
            h["contents"]["value"]
                .as_str()
                .unwrap()
                .contains("Dig a tunnel."),
            "{h}"
        );
        // Renaming a local touches its function only, and not the comment.
        let mut p = at(8, 12);
        p["newName"] = json!("count");
        let e = &s.handle(&req(6, "textDocument/rename", p))[0]["result"];
        let edits = e["changes"][&uri].as_array().unwrap();
        let lines: Vec<u64> = edits
            .iter()
            .map(|e| e["range"]["start"]["line"].as_u64().unwrap())
            .collect();
        assert_eq!(lines, vec![7, 8, 8], "{e}");
        let _ = std::fs::remove_dir_all(root);
    }
}
