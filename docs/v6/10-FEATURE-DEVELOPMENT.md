# 10. FEATURE DEVELOPMENT

How a v6 feature goes from idea to merge. Same flow as v5, with PSI and AI
specifics.

## Steps
1. **Place it.** Pick the lowest crate that can own it (lang → services →
   core → ui → app). New logic goes in a new file you own; hub files
   (`command.rs`, `state.rs`, `app.rs`, `actions.rs`, `main_window.rs`) get
   only appended variants/arms.
2. **State and commands.** A user action is a `Command`; anything with I/O is
   an effect returned by `AppState::apply` and handled in `app.rs::effect()`.
3. **Windows.** A new `WindowId` needs a menu entry and a shortcut, and must
   say which editions mount it (`WindowId::in_edition`).
4. **Editions.** Language-specific behaviour checks `edition::allows(Language)`;
   user folders via `edition::Dirs`; child processes via `lsp::tool_command`.
5. **Tests** next to the code (`#[cfg(test)]`) plus an integration test in
   `crates/*/tests` when it crosses crates. See [[14-TESTING-QA]].
6. **Gates**: `scripts/check --quick` (fmt, clippy `-D warnings`), then the
   tests of the crates touched.
7. **Record**: a row for "Critical changes" in `docs/INDEX.md` (integrator
   adds it) when a hub type, dependency, effect, command or crate link changes.

## PSI-based features (planned pattern)
Status: **planned** (PSI core in progress).
- Read structure through `PsiFile` queries, not raw tree-sitter nodes.
- Name lookups through `daedalus-psi-resolve`; project-wide through the index.
- An inspection returns diagnostics with optional quick fixes; a quick fix or
  refactoring returns a `FileEdit` plan, applied by core (one undo step).
- Languages without a grammar use `lexical::build` and degrade gracefully.

## AI-based features (planned pattern)
Status: **planned** (AI crate in progress).
- Hidden unless `[ai] enabled = true`.
- Context only from `daedalus_ai::psi_context` (bounded; no whole-project
  upload, there is nowhere to upload to anyway: loopback only).
- The request is an effect run by the app shell; cancellable; streamed output
  arrives as commands.
- A new prompt gets cases in `ai/datasets-evals` and is scored with
  `daedalus-ai-eval` before it ships.

## Brand in features
Use `Icon::Logo` (Gold centre) where the mark is shown in colour,
`Icon::LogoMono` for faded or list uses. Never redraw the mark by hand; the
paths come from the kit (see [[02-DESIGN]]).
