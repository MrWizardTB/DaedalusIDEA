# Daedalus 5.0: audit results and plan

Status: **proposal**, written 2026-12-06 on branch `v5/phase1-audit` (from `v4.3.0`).
Updated 2026-12-06: the Phase 1 fixes shipped as **4.3.1** in all 13 IDEs. Step 3 is
in [v5-platform-extraction.md](v5-platform-extraction.md), Step 4 in
[v5-debuggers-and-performance.md](v5-debuggers-and-performance.md).
Nothing here is released, pushed or tagged. Items marked *decision* need a go-ahead.

## 0. Corrections to the brief

- The current release is **4.3.0**, not 4.2.1. Live Edit, Build/Rebuild/Clean,
  build on save, before-launch steps, `.env` files and `$MACRO$`s shipped in
  4.3.0; the audit below was run against `v4.3.0`.
- Shared crates already exist per repo (`daedalus-lang`, `-services`, `-core`,
  `-ui`, `-app`); every IDE repo is a full copy of them. The new crates the brief
  names belong in the planned **DaedalusIDEA** platform extraction (not started,
  needs its own go-ahead), not as a 14th copy in each repo. See §2.
- `todo!()` / `unimplemented!()`: none in product code. The audit is therefore
  behavioural: one test per claim in the brief, fix what fails.

## 1. Phase 1: repair checklist

### Fixed on `v5/phase1-audit` (DaedalusRust; to be ported to the 12 editions)

Port dry run: the patch applies with a plain `git apply` to Web (standing in for
the 11 identical non-Lite editions) and Lite at `v4.3.0`; both build with tests,
and the new tests pass in Web.

| # | Area | Defect | Fix | Test |
|---|------|--------|-----|------|
| 1 | Git | `save_all_quietly` dropped save errors before Checkout, Pull, Stash, Stash apply/pop and Commit. A tab that failed to save let the checkout run; its stale text could later be saved over the new branch. It also skipped the save tidy (trailing spaces, final newline), so commits differed from normal saves. | `save_before_git` goes through the normal save (tidy + error report); the Git operation is cancelled when a save fails. | `git_ui::a_failed_save_cancels_a_checkout` |
| 2 | Live Edit | Turning the **live-edit** plugin off left a running server serving unsaved text, and hid its Stop command. | The app stops the server once the plugin is off. | `live_edit_sync::stops_when_switched_off_or_the_project_changes` |
| 3 | Live Edit | Opening another project in the same window kept serving the previous project's folder, with its URL still in the status bar. | The server remembers its project and stops when another one opens. | same |
| 4 | Run config | An input file using a file macro with no editor open failed as "Input file not found: /p/$FILE_DIR$/in.txt" (the macro error was swallowed). | `RunConfig::input` returns the macro error ("Input file: $FILE_DIR$ needs a file open"). | `run::an_input_file_macro_without_a_file_is_an_error_not_a_literal_path` |

### Verified correct (tests added, no change needed)

- Before-launch steps run in order; the first failure, **Stop**, or a step that
  cannot start (tool missing) cancels the remaining steps and the program.
  (`state::build_queue_runs_steps_in_order_and_stops_at_a_failure`, extended)
- `$FILE$`, `$FILE_DIR$`, `$FILE_NAME$`, `$FILE_NAME_WITHOUT_EXTENSION$`,
  `$PROJECT_NAME$`, `$PROJECT_DIR$`, `$USER_HOME$` expand in command, program
  arguments, working directory, environment values and input file
  (`run::macros_expand_in_every_launch_field`).
- Configuration variables override `.env` values (existing test).
- Build on save vs re-run on save: no double trigger (re-run wins; nothing
  starts while a process runs or a queue is pending); no save recursion.
- Live Edit debounce is 250 ms; CSS swap / reload were checked in a browser for 4.3.0.
- Every command the core forwards to the app layer has a handler (the core
  `match` is exhaustive; the 40 forwarded effects are all handled in `app.rs`).

### Cross-IDE drift (Phase 1.3)

Blob-level comparison of `crates/` at `v4.3.0` in all 13 repos:

- **Code: no drift.** The 11 non-Lite editions are byte-identical to each other
  in every shared file. They differ from Rust only in the known 12 Cargo-window /
  edition files; Lite differs from Rust only in `daedalus-app/Cargo.toml`.
  Keymaps, Search Everywhere, the Git window and theme tokens are therefore the
  same code everywhere.
- **Branding:** Data and DevOps ship the same `hero.png`; Lite ships Rust's. (*art needed*)

### Known gaps, not fixable by a patch (*decision*)

- **Java/Kotlin debugging**: no JDWP adapter (`java-debug`) is bundled; Debug in
  Gradle/Maven configurations reports this. Needed for Daedalus Java to match IDEA.
- **Node debugging**: no `js-debug` bundled (Web, Lite).
- DaedalusLearn `main` at HEAD embeds its icon from `../../DaedalusRust/…`, a path
  the 2026-12-06 layout move broke; the repo's uncommitted edit is untouched.

### Not yet audited (next sessions)

LSP lifecycle under crash/restart and multi-root; DAP stdin/stdout interleaving;
PTY resize and shell detection on macOS/Windows (needs those runners); Pad/HUB
menus. Each gets the same treatment: a failing test first.

## 2. Workspace and migration blueprint (*decision*)

Proposed: do the DaedalusIDEA extraction first, then add v5 crates there once,
instead of to 13 copies.

```
IDEs/DaedalusIDEA/            platform workspace, tagged (v5.0.0-alpha.N)
  crates/daedalus-lang        (moved) buffer, syntax, starters, editions
  crates/daedalus-services    (moved) run, build, lsp, dap, vcs, live_edit, …
  crates/daedalus-core        (moved) AppState, commands
  crates/daedalus-ui          (moved) egui windows
  crates/daedalus-history     NEW  local history store (§3)
  crates/daedalus-intentions  NEW  IntentionProvider registry, tree-sitter intentions, postfix
  crates/daedalus-db          NEW  SQL/ER/data-grid shared by Data, DevOps, PHP, Python, Java, C#, Web
  crates/daedalus-academy     NEW  course model, checker, skill graph, Educator Studio (feature "academy")
IDEs/Daedalus<Edition>/       thin: Cargo.toml features + edition.rs + branding + daedalus-app
```

Editions depend on DaedalusIDEA by git tag, with a local `[patch]` in a root
`.cargo/config.toml` for development. That replaces the patch + `git apply --3way`
porting pipeline. The Cargo window stays behind an edition feature.

**Academy without startup cost**: `daedalus-academy` is a regular dependency, but
nothing in it runs until View › Daedalus Academy or Welcome › Academy is opened.
Courses are parsed and the SQLite store is opened lazily on first use, and the
tool window is not constructed before that.

**v4 Learn → v5 Academy migration** (in HUB and on Academy's first open):
`<data>/daedalus-learn/memory.db` → `<data>/daedalus/academy.db`.

| Learn (v4) | Academy (v5) |
|---|---|
| `nodes(kind='skill')` | `concepts(id, language, name)` |
| `nodes(kind='task')` | `tasks(id, course='legacy-learn', stage=0)` |
| `nodes(kind='mistake')` + `edges(rel='stumbled_on', weight)` | `stumbles(concept, mistake, count)` |
| `edges(rel='practises')` | `task_concepts(task, concept)` |
| `attempts(*)` | `attempts(task, at, passed, cases_passed, cases_total, mistake)` (copied verbatim) |

The migration is idempotent (`schema_version` table, `INSERT OR IGNORE`), never
deletes the v4 file, and runs in a transaction. Learn's 17 TOML tasks become a
`legacy-learn` course in `.dacademy` form.

## 3. Core types (sketches)

```rust
// daedalus-academy
pub struct Course { pub id: String, pub title: String, pub language: Language,
                    pub kind: CourseKind, pub stages: Vec<Stage> }
pub enum CourseKind { Project, Lessons }
pub struct Stage { pub id: String, pub title: String, pub theory_md: String,
                   pub files: Vec<StageFile>, pub check: Check, pub hints: Vec<String>,
                   pub concepts: Vec<String>, pub lab: Option<Lab> }
pub struct StageFile { pub path: RelPath, pub visible: bool,
                       pub placeholders: Vec<AnswerPlaceholder> }
/// An editable span in an otherwise read-only file. Offsets are in chars of the
/// stage's template text; they move with edits (like editor markers).
pub struct AnswerPlaceholder { pub start: usize, pub end: usize,
                               pub hint: Option<String>, pub reference: String }
pub enum Check { Command { run: String, expect_exit: i32 },   // cargo test, pytest, …
                 Io { cases: Vec<IoCase> },                      // Learn's model
                 Hidden { files: Vec<StageFile>, run: String } }
pub enum Lab { UseDebugger { break_at: Location, inspect: String },
               UseRefactoring { intention_id: String } }
// `.dacademy`: a zip with course.toml + stages/<id>/… ; version field for forward compat.

pub trait SkillGraphStore {
    fn record(&mut self, a: &Attempt) -> Result<(), StoreError>;
    fn mastery(&self, language: &str) -> Vec<ConceptMastery>;
    fn hotspots(&self, language: &str, limit: usize) -> Vec<Stumble>;
    fn due_drills(&self, today: Date) -> Vec<DrillCard>;   // SM-2 style intervals
}

// daedalus-intentions
pub trait IntentionProvider: Send + Sync {
    fn id(&self) -> &'static str;
    fn applies(&self, ctx: &IntentionContext<'_>) -> bool;      // cheap, tree-sitter only
    fn edits(&self, ctx: &IntentionContext<'_>) -> Option<WorkspaceEdit>;
}
pub struct IntentionContext<'a> { pub language: Language, pub tree: &'a tree_sitter::Tree,
                                  pub text: &'a Rope, pub selection: Range<usize> }

// daedalus-ui / debugger
pub struct InlineDebugOverlay { pub frame: FrameId,
                                pub values: BTreeMap<u32 /*line*/, Vec<(String, String)>> }

// daedalus-history
pub trait LocalHistoryStore {
    fn snapshot(&mut self, path: &Path, text: &str, cause: Cause) -> Result<RevId, HistError>;
    fn revisions(&self, path: &Path) -> Vec<RevInfo>;
    fn read(&self, rev: RevId) -> Result<String, HistError>;
    fn prune(&mut self, keep_days: u32, max_bytes: u64);
}
// Storage: content-addressed zstd blobs + SQLite index under <data>/daedalus/history.
```

## 4. Phasing and guardrails

| Milestone | Content | Exit criteria |
|---|---|---|
| 4.3.1 (released 2026-12-06) | Phase 1 fixes above, ported to 12 editions | Gates green in 13 repos (done) |
| 5.0-alpha (alpha.1 2026-12-06: M1 + GPU driver selection) | M1: DaedalusIDEA extraction (done); M2: `daedalus-academy` wired in, then Learn retired with the SQLite progress migrator; GPU driver selection (done: 131 → 65 MB idle, 131–143 → 99–119 ms warm); `daedalus-history`; Alt+Enter with first 10 tree-sitter intentions; Ctrl+W / Ctrl+Shift+W | No startup or RAM regression vs §5 baseline |
| 5.0-beta | `daedalus-academy` (course model, Check, placeholders, Learn migration, 3 project tracks: Rust HTTP server, Python task API, Web reactive app); inline debug values; test runner tree | Academy closed ⇒ 0 extra allocations at start (measured) |
| 5.0-rc | Educator Studio + `.dacademy` export; JDWP and js-debug adapters; `.http` client; `daedalus-db` shared grid; HUB Learn card → Academy migrator | All 13 editions pass gates; migration tested on a real v4 DB |
| 5.0.0 | Per-edition extras in priority order, release | Guardrails below hold on Linux, macOS, Windows CI |

Guardrails (per edition, release build, measured in CI, not just asserted): cold start to first
frame < 150 ms, idle RSS < 120 MB with no project open, no Academy/intention/history code
reached before first use.

## 5. Measured baseline (4.3.0 + this branch, Linux x86-64)

Release build (`lto = "thin"`, not the stripped `dist` profile), X11, no project
open, a fresh settings folder per run; exec → first mapped window, then RSS after
5 s idle (`scripts/measure-startup target/release/daedalus 5`):

| Run | 1 (cold) | 2 | 3 | 4 | 5 | Target |
|---|---|---|---|---|---|---|
| Time to window | 291 ms | 218 ms | 209 ms | 196 ms | 227 ms | < 150 ms |
| Idle RSS | 144 MB | 139 MB | 142 MB | 139 MB | 139 MB | < 120 MB |

These runs used a fresh settings folder each time, so **every run was a cold start**
(empty GPU shader cache). Warm starts on 4.3.1 measure about 180–250 ms on a loaded
machine and ~136 MB; the breakdown, and the change that brings idle RSS to ~63 MB, are in
[v5-debuggers-and-performance.md](v5-debuggers-and-performance.md). `scripts/measure-startup`
now reports one cold run and N warm runs, with CPU time to window.

## 6. Decisions

1. DaedalusIDEA extraction first: **yes** (5.0-alpha milestone 1).
2. DaedalusLearn: **kept in 4.3.1**; retired at 5.0-alpha milestone 2, after
   `daedalus-academy` is wired into the platform, with the SQLite progress migrator.
3. java-debug (EPL-1.0) and js-debug (MIT): **downloaded on demand**, pinned and
   checksummed, managed by HUB Doctor and the IDE; never bundled, never loaded at start.
4. Fixes: **shipped as 4.3.1**.
5. Hero art for Data/DevOps/Lite: open.

## 7. Live Edit as a run configuration (5.0-alpha, branch `v5-live-edit-run-config`)

Live Edit is no longer a built-in plugin with a global toolbar globe, Ctrl+Shift+L, a status-bar widget and a `live-view` → `live-edit` settings migration; all of that is gone. It is a run configuration type, `RunKind::LiveEdit`, offered where the edition has the `live-edit` capability (Web, PHP, Lite; see [[Editions]]).

- Fields (`RunConfig::live`): mode **Serve** (an HTML file or folder, macros such as `$FILE$` expand; empty = the project's web root) or **Proxy** (an `http://` dev server on loopback, such as PHP's or Vite's; the target is then its document root), port on 127.0.0.1 (0 = any free port), open the browser. Environment variables and the `.env` file go to the configuration's before-launch steps (a server has no process environment); a missing `.env` stops Run before anything starts.
- Run starts the server as the run (`Queued::Live` → `Command::StartLiveRun`, held by the app's `Processes`): the Run console prints the clickable URL, Stop (or opening another project, or quitting) stops it and waits for its threads, so the port is free at once. Nothing is loaded or spawned before Run.
- Project tree › right-click an `.html` file › **Run Live Edit** adds a temporary configuration for that page (reused next time, at most 5, never written to `run.toml`; editing it in the dialog keeps it), selects it and runs it.
- Proxy mode passes every method through, injects the script into HTML (chunked or not; Content-Length recomputed; Accept-Encoding dropped so pages arrive plain), tunnels WebSocket upgrades (the dev server's own hot reload keeps working), rewrites redirects back to Live Edit, and answers unsaved CSS/JS/HTML under the document root from the editor. The Host check and loopback-only rules apply to every request.
- Checked in headless Chromium against the real server (2026-12-07): unsaved CSS swaps without a reload, unsaved HTML reloads, and through a proxied `python -m http.server` the script is injected, a save reloads and unsaved CSS swaps in place.

