//! The PSI of open editors: one cached [`PsiFile`] per tab, built from the
//! tab's own tree-sitter tree (no re-parse) when its buffer version
//! changes, and what hangs off it:
//!
//! - colours of injected code inside string literals (SQL in Python,
//!   Rust, JS/TS, PHP, …), painted over the host's highlighting;
//! - inspections (`daedalus-psi-inspections`), run on a worker thread by
//!   the app shell ([`AppState::refresh_psi`] hands out an
//!   [`InspectJob`], [`run_inspections`] does the work, the result comes
//!   back as `Command::InspectionsDone`) and merged into Problems with
//!   source `Daedalus`;
//! - breadcrumbs ([`AppState::psi_crumbs`]) and quick fixes for Alt+Enter.
//!
//! Cost: building the PSI of a 10k-line file takes ~25 ms, so files above
//! [`SYNC_LINES`] are rebuilt only once typing pauses for [`IDLE`].

use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use daedalus_psi_core::{PsiFile, PsiKind, TextRange};
use daedalus_psi_inspections::{Problem, Severity as PSeverity};

use crate::lsp::{ColumnUnit, Diagnostic, Severity};
use crate::state::{AppState, EditorTab};
use crate::syntax::Highlight;

/// Files up to this many lines get their PSI rebuilt on every change.
pub const SYNC_LINES: usize = 3000;
/// Larger files wait for this long without edits.
pub const IDLE: Duration = Duration::from_millis(400);
/// The `source` of diagnostics from Daedalus' own inspections.
pub const SOURCE: &str = "Daedalus";

/// The PSI of one editor tab.
#[derive(Debug, Default)]
pub struct TabPsi {
    /// Built for buffer version `version`.
    pub file: Option<Arc<PsiFile>>,
    pub version: u64,
    /// Colours of injected code, host byte ranges, sorted.
    pub injected: Arc<Vec<(Range<usize>, Highlight)>>,
    /// Inspection results for `problems_version`.
    pub problems: Arc<Vec<Problem>>,
    pub problems_version: Option<u64>,
    /// An inspection job is out for this version.
    pub inspecting: Option<u64>,
    /// The first time the current (unbuilt) version was seen.
    seen: Option<(u64, Instant)>,
    /// When `refresh_psi` last rebuilt it (inspections wait for a pause).
    built_at: Option<Instant>,
}

impl TabPsi {
    /// The PSI, if it matches buffer version `v`.
    pub fn fresh(&self, v: u64) -> Option<&Arc<PsiFile>> {
        self.file.as_ref().filter(|_| self.version == v)
    }
}

/// Inspections to run on a worker thread.
#[derive(Clone, Debug)]
pub struct InspectJob {
    pub path: PathBuf,
    pub version: u64,
    pub file: Arc<PsiFile>,
}

/// The result of an [`InspectJob`] (`Command::InspectionsDone`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InspectionsDone {
    pub path: PathBuf,
    pub version: u64,
    pub problems: Vec<Problem>,
    pub diagnostics: Vec<Diagnostic>,
}

/// One breadcrumb: a named element around the caret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crumb {
    pub label: String,
    pub kind: PsiKind,
    /// Zero-based line of its name (the jump target).
    pub line: usize,
}

fn severity(s: PSeverity) -> Severity {
    match s {
        PSeverity::Error => Severity::Error,
        PSeverity::Warning => Severity::Warning,
        PSeverity::Info => Severity::Info,
    }
}

/// Problems as diagnostics (byte columns) with source `Daedalus`.
pub fn to_diagnostics(
    path: &std::path::Path,
    file: &PsiFile,
    problems: &[Problem],
) -> Vec<Diagnostic> {
    problems
        .iter()
        .map(|p| {
            let (line, col) = file.line_col(p.range.start);
            let (end_line, end_col) = file.line_col(p.range.end);
            Diagnostic {
                path: path.to_path_buf(),
                line,
                col,
                end_line,
                end_col,
                unit: ColumnUnit::Utf8,
                severity: severity(p.severity),
                message: p.message.clone(),
                source: Some(SOURCE.into()),
                code: Some(p.inspection.into()),
            }
        })
        .collect()
}

/// Run every inspection (worker thread).
pub fn run_inspections(job: &InspectJob) -> InspectionsDone {
    let problems = daedalus_psi_inspections::run(&job.file, job.file.text());
    let diagnostics = to_diagnostics(&job.path, &job.file, &problems);
    InspectionsDone {
        path: job.path.clone(),
        version: job.version,
        problems,
        diagnostics,
    }
}

/// Build the PSI of `tab` now (from its tree, or lexical without one),
/// with its injected-code colours.
pub fn build_tab_psi(tab: &mut EditorTab) {
    tab.sync_syntax();
    let version = tab.buffer.version();
    if tab.psi.fresh(version).is_some() {
        return;
    }
    let text = tab.buffer.rope().to_string();
    let file = match tab.syntax.as_ref().and_then(|s| s.tree()) {
        Some(tree) => daedalus_psi_parser::psi_from_tree(tab.language, &text, tree, version),
        None => daedalus_psi_parser::lexical_psi(tab.language, &text, version),
    };
    let mut injected: Vec<(Range<usize>, Highlight)> =
        daedalus_psi_inject::find_injections(&file, tab.language)
            .iter()
            .filter(|i| i.in_string())
            .flat_map(daedalus_psi_inject::highlights)
            .map(|(r, h)| (r.as_range(), h))
            .collect();
    injected.sort_by_key(|(r, _)| r.start);
    tab.psi.file = Some(Arc::new(file));
    tab.psi.version = version;
    tab.psi.injected = Arc::new(injected);
    tab.psi.seen = None;
}

/// Paint injected-code colours of `tab` over `out` (one class per byte of
/// each of `lines`, as `Syntax::highlight_lines` returns). Only while the
/// PSI matches the buffer.
pub fn overlay_injections(tab: &EditorTab, lines: Range<usize>, out: &mut [Vec<Highlight>]) {
    if tab.psi.fresh(tab.buffer.version()).is_none() || tab.psi.injected.is_empty() {
        return;
    }
    let rope = tab.buffer.rope();
    for (i, l) in lines.enumerate() {
        let Some(row) = out.get_mut(i) else { break };
        if l >= rope.len_lines() {
            break;
        }
        let ls = rope.line_to_byte(l);
        let le = ls + row.len();
        let spans = &tab.psi.injected;
        let first = spans.partition_point(|(r, _)| r.end <= ls);
        for (r, h) in spans[first..].iter().take_while(|(r, _)| r.start < le) {
            let (a, z) = (r.start.max(ls) - ls, r.end.min(le) - ls);
            for x in row.iter_mut().take(z).skip(a) {
                *x = *h;
            }
        }
    }
}

impl AppState {
    /// Keep the active tab's PSI current: rebuild it after a change (at
    /// once for small files, after [`IDLE`] for large ones) and return an
    /// inspection job when its problems are out of date. The app shell
    /// calls this once per frame and runs the job on a worker thread.
    pub fn refresh_psi(&mut self, now: Instant) -> Option<InspectJob> {
        let tab = self.active_tab_mut()?;
        let version = tab.buffer.version();
        if tab.psi.fresh(version).is_none() {
            let since = match tab.psi.seen {
                Some((v, t)) if v == version => t,
                _ => {
                    tab.psi.seen = Some((version, now));
                    now
                }
            };
            if tab.buffer.len_lines() > SYNC_LINES && now.duration_since(since) < IDLE {
                return None;
            }
            build_tab_psi(tab);
            tab.psi.built_at = Some(now);
        }
        if crate::edition::is_edu() {
            return None;
        }
        let path = tab.path.clone()?;
        // One job per tab at a time, and only once typing pauses.
        if tab.psi.problems_version == Some(version)
            || tab.psi.inspecting.is_some()
            || tab
                .psi
                .built_at
                .is_some_and(|t| now.duration_since(t) < IDLE)
        {
            return None;
        }
        tab.psi.inspecting = Some(version);
        Some(InspectJob {
            path,
            version,
            file: tab.psi.file.clone()?,
        })
    }

    /// Whether the active tab still waits for its PSI or inspections (the
    /// app looks again after [`IDLE`]).
    pub fn psi_pending(&self) -> bool {
        let Some(tab) = self.active_tab() else {
            return false;
        };
        let v = tab.buffer.version();
        tab.psi.fresh(v).is_none()
            || (tab.path.is_some()
                && !crate::edition::is_edu()
                && tab.psi.problems_version != Some(v))
    }

    /// Inspections finished: keep them if the tab has not changed since,
    /// and merge them into Problems (the language server's items stay).
    pub(crate) fn inspections_done(&mut self, done: InspectionsDone) {
        let Some(tab) = self
            .editors
            .iter_mut()
            .find(|t| t.path.as_ref() == Some(&done.path))
        else {
            return;
        };
        tab.psi.inspecting = None;
        if tab.buffer.version() != done.version {
            return;
        }
        tab.psi.problems = Arc::new(done.problems);
        tab.psi.problems_version = Some(done.version);
        self.merge_daedalus_diagnostics(done.path, done.diagnostics);
    }

    /// Replace the `Daedalus` diagnostics of `path`, keeping the others.
    pub(crate) fn merge_daedalus_diagnostics(&mut self, path: PathBuf, ours: Vec<Diagnostic>) {
        let mut items: Vec<Diagnostic> = self
            .problems
            .by_file
            .remove(&path)
            .unwrap_or_default()
            .into_iter()
            .filter(|d| d.source.as_deref() != Some(SOURCE))
            .collect();
        items.extend(ours);
        if !items.is_empty() {
            self.problems.by_file.insert(path, items);
        }
    }

    /// A language server published diagnostics for `path`: they replace
    /// its earlier ones, the `Daedalus` inspections stay.
    pub(crate) fn server_diagnostics(&mut self, path: PathBuf, items: Vec<Diagnostic>) {
        let ours: Vec<Diagnostic> = self
            .problems
            .by_file
            .remove(&path)
            .unwrap_or_default()
            .into_iter()
            .filter(|d| d.source.as_deref() == Some(SOURCE))
            .collect();
        let mut all = items;
        all.extend(ours);
        if !all.is_empty() {
            self.problems.by_file.insert(path, all);
        }
    }

    /// The active tab's problems for its current text, computing them now
    /// (on the caller's thread) when the worker has not delivered yet.
    pub(crate) fn current_problems(&mut self) -> Option<(Arc<PsiFile>, Arc<Vec<Problem>>)> {
        if crate::edition::is_edu() {
            return None;
        }
        let tab = self.active_tab_mut()?;
        build_tab_psi(tab);
        let version = tab.buffer.version();
        let file = tab.psi.fresh(version)?.clone();
        if tab.psi.problems_version != Some(version) {
            tab.psi.problems = Arc::new(daedalus_psi_inspections::run(&file, file.text()));
            tab.psi.problems_version = Some(version);
            if let Some(p) = tab.path.clone() {
                let d = to_diagnostics(&p, &file, &tab.psi.problems);
                self.merge_daedalus_diagnostics(p, d);
            }
        }
        let tab = self.active_tab()?;
        Some((file, tab.psi.problems.clone()))
    }

    /// Quick fixes at the caret of the active tab, as Alt+Enter entries
    /// (char ranges).
    pub(crate) fn quick_fixes(&mut self) -> Vec<crate::intentions_state::Intention> {
        let Some((_file, problems)) = self.current_problems() else {
            return Vec::new();
        };
        let Some(tab) = self.active_tab() else {
            return Vec::new();
        };
        let rope = tab.buffer.rope();
        let caret = rope.char_to_byte(tab.buffer.cursor().min(rope.len_chars())) as u32;
        let to_chars =
            |r: TextRange| rope.byte_to_char(r.start as usize)..rope.byte_to_char(r.end as usize);
        daedalus_psi_inspections::fixes_at(&problems, caret)
            .into_iter()
            .map(|(p, f)| crate::intentions_state::Intention {
                id: p.inspection,
                title: f.title.clone(),
                edits: f
                    .edits
                    .iter()
                    .map(|(r, t)| (to_chars(*r), t.clone()))
                    .collect(),
                select: None,
            })
            .collect()
    }

    /// Named elements around the caret of the active tab, outermost first
    /// (`impl Maze › fn solve`); `None` until its PSI is current.
    pub fn psi_crumbs(&self) -> Option<Vec<Crumb>> {
        let tab = self.active_tab()?;
        let file = tab.psi.fresh(tab.buffer.version())?;
        let rope = tab.buffer.rope();
        let caret = rope.char_to_byte(tab.buffer.cursor().min(rope.len_chars())) as u32;
        let at = file.element_at(caret);
        let mut out: Vec<Crumb> = file
            .ancestors_and_self(at)
            .filter_map(|e| {
                let kind = file.kind(e);
                if !(kind.is_structural() || kind == PsiKind::Impl) {
                    return None;
                }
                let name_range = file.name_range(e)?;
                let name = file.slice(name_range);
                if name.is_empty() {
                    return None;
                }
                let label = match kind {
                    PsiKind::Impl => format!("impl {name}"),
                    _ => name.to_owned(),
                };
                Some(Crumb {
                    label,
                    kind,
                    line: file.line_of(name_range.start),
                })
            })
            .collect();
        out.reverse();
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Command, TextBuffer};

    fn tab(s: &mut AppState, name: &str, text: &str, cursor: usize) {
        let path = std::env::temp_dir().join(format!("dd-psi-state-{}-{name}", std::process::id()));
        let mut t = EditorTab::new(name, Some(path), TextBuffer::from_text(text));
        t.buffer.set_cursor(cursor, false);
        s.editors.push(t);
        s.active_editor = Some(s.editors.len() - 1);
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-rust"),
        ignore = "needs grammars not in this edition: rust"
    )]
    fn crumbs_inspections_and_problems_merge() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        let src =
            "struct Maze;\nimpl Maze {\n    fn solve(&self) {\n        let unused = 1;\n    }\n}\n";
        tab(&mut s, "maze.rs", src, src.find("unused").unwrap());
        let t0 = Instant::now();
        assert!(s.refresh_psi(t0).is_none(), "inspections wait for a pause");
        let job = s.refresh_psi(t0 + IDLE).expect("an inspection job");
        assert!(s.refresh_psi(t0 + IDLE * 2).is_none(), "one job at a time");
        let crumbs: Vec<String> = s
            .psi_crumbs()
            .unwrap()
            .into_iter()
            .map(|c| c.label)
            .collect();
        assert_eq!(crumbs, ["impl Maze", "solve"]);
        // A language server's diagnostic, then ours: both stay.
        let path = job.path.clone();
        let lsp_item = Diagnostic {
            path: path.clone(),
            line: 0,
            col: 0,
            end_line: 0,
            end_col: 1,
            unit: ColumnUnit::Utf16,
            severity: Severity::Error,
            message: "from the server".into(),
            source: Some("rust-analyzer".into()),
            code: None,
        };
        s.apply(Command::Diagnostics {
            path: path.clone(),
            items: vec![lsp_item.clone()],
        });
        s.apply(Command::InspectionsDone(Box::new(run_inspections(&job))));
        let items = &s.problems.by_file[&path];
        assert_eq!(items.len(), 2, "{items:?}");
        assert!(
            items
                .iter()
                .any(|d| d.source.as_deref() == Some(SOURCE) && d.line == 3)
        );
        // The server publishes again: ours are kept.
        s.apply(Command::Diagnostics {
            path: path.clone(),
            items: vec![],
        });
        assert_eq!(s.problems.by_file[&path].len(), 1);
        assert_eq!(s.problems.by_file[&path][0].source.as_deref(), Some(SOURCE));
        // An edit makes a stale result useless.
        s.apply(Command::Edit(crate::EditorAction::Insert(" ".into())));
        let stale = run_inspections(&job);
        s.apply(Command::InspectionsDone(Box::new(stale)));
        assert!(
            s.active_tab().unwrap().psi.problems_version
                != Some(s.active_tab().unwrap().buffer.version())
        );
    }

    #[test]
    #[cfg_attr(
        not(feature = "grammar-python"),
        ignore = "needs grammars not in this edition: python"
    )]
    fn injected_sql_is_coloured_and_large_files_wait() {
        let _langs = crate::edition::all_languages();
        let mut s = AppState::default();
        let src = "q = \"SELECT name FROM users\"\n";
        tab(&mut s, "q.py", src, 0);
        s.refresh_psi(Instant::now());
        let t = s.active_tab().unwrap();
        let mut hl = vec![vec![Highlight::Plain; src.len()]];
        overlay_injections(t, 0..1, &mut hl);
        let at = src.find("SELECT").unwrap();
        assert_eq!(hl[0][at], Highlight::Keyword);
        assert_eq!(hl[0][0], Highlight::Plain);

        let big = "x = 1\n".repeat(SYNC_LINES + 10);
        tab(&mut s, "big.py", &big, 0);
        let t0 = Instant::now();
        assert!(s.refresh_psi(t0).is_none(), "waits for a pause");
        assert!(s.active_tab().unwrap().psi.file.is_none());
        s.refresh_psi(t0 + IDLE);
        assert!(s.active_tab().unwrap().psi.file.is_some());
    }
}
