# daedalusIDEA — Project Index

Read this first. It is the short map; open source files only for the task at hand.
Refresh: `scripts/refresh-index` (rebuilds the code graph and Obsidian vault, no LLM).
Deeper lookups: `graphify query "<question>"`, `graphify explain "<Symbol>"`,
`graphify path "<A>" "<B>"`. Full graph: `graphify-out/GRAPH_REPORT.md`, vault: `graphify-out/obsidian/`.

## Crates (dependency direction)

```
daedalus-app  ──►  daedalus-ui  ──►  daedalus-core
   (eframe shell,      (egui windows,      (state, commands, buffer,
    LSP/DAP/process     editor view,        languages, servers, vcs,
    I/O, effects)       widgets, icons)     templates — no UI)
```
- core has no egui dependency; ui renders `AppState` and pushes `Command`s; app executes effects.

## Hub types (most connected — changes here ripple everywhere)
| Symbol | Where | Role |
|---|---|---|
| `Command` | core/command.rs | every user action; UI → bus → `AppState::apply` |
| `AppState` | core/state.rs | single source of truth; `apply` returns effects for app |
| `CommandBus` | core/command.rs | queue between UI and state |
| `Language` | core/language.rs | built-ins + `Extra(u8)` → `more_languages::EXTRA` |
| `TextBuffer` | core/buffer.rs | ropey-backed text, edits, undo |
| `WindowId` | core/command.rs | every tool window; must be in menu + have shortcut |
| `Icon`, `ui_font()`, `text()` | ui/icons.rs, ui/theme.rs | shared rendering |

## Heaviest cross-crate links
- ui/main_window, actions, editor_view, debugger, settings → core::command / core::state
- ui/version_control → core::vcs (git2) · ui/search_everywhere → core::search
- ui/plugins → core::plugins · ui/new_project → core::new_project (+ starters)
- app/debug_adapter → core::dap · app/language_server → core::lsp + core::servers

## External dependencies (approved list — ask before adding any other)
eframe, egui, ropey, tree-sitter (+ grammars: bash c cpp css go html java javascript json
kotlin-ng md python rust toml-ng typescript), lsp-types, git2, portable-pty, rusqlite,
serde, serde_json, toml, resvg (*approval still pending*).

## Invariants / gotchas
- An effect returned from `AppState::apply` must have a handler in `app.rs::effect()`;
  unhandled ones now report "Internal error: nothing handles …" (bug fixed in 6f0a8bf).
- Build only via `scripts/cargo-safe …`; never two builds at once.
- Commit identity `daedalus <daedalus@localhost>`; never the user's email.
- Placeholder data must be clearly marked.
- Acceptance: release build with no warnings, clippy `-D warnings` clean, layout OK at
  1440×900 and 1280 px, every window in menu + shortcut (test `every_window_is_in_the_menu`),
  10k-line scroll < 16 ms (test `editor_perf`, release only).

## Critical changes (newest first)
| Commit | Change | Impact |
|---|---|---|
| 6f0a8bf | Tree OpenNode opens file directly; unhandled effects reported | core/state, app/app |
| 24260ff | 31 project starters + New File for every language | core/starters, new_project, file_ops |
| 8b3e1c1 | ~66 server-only languages (langserver.org) | core/more_languages, lsp, servers, plugins |
| 7b48483 | Toolchains found outside desktop PATH | app process spawning |
| 1309210, cd9241f | One-click language servers, server-driven IntelliSense | core/servers, intellisense |
| b53aa53 | Debugger over DAP (gdb -i=dap) | core/dap, app/debug_adapter |
| 81706f9, c5f59b6 | Git window/diff, clone, init via git2 | core/vcs |
| 0175855 | LSP diagnostics (rust-analyzer) | app/language_server |
| 2e9f596 | Real file tree, editing, tree-sitter highlighting | core/buffer, syntax |
| 67daab0 | Workspace skeleton | all |

## Open items
- Acceptance re-check in progress (perf test, layout at 1280 px) — not yet re-run.
- Approval pending: tree-sitter grammars for the server-only languages; `resvg`.
- Placeholder: Java/Kotlin/Node debug adapters.
- 22 starters untested (toolchains missing; Zig download blocked).
