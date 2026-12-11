# 05. API

Daedalus has no network API. "API" here means the internal contracts between
crates. The v5 contracts stay; v6 adds PSI and AI contracts.

## Command bus (shipped)
- UI pushes `Command`s onto the `CommandBus` (`daedalus-core/src/command.rs`).
- `AppState::apply(Command)` is the only state change; it returns effects.
- `daedalus-app/src/app.rs::effect()` runs each effect (process, file, network)
  and feeds results back as `Command`s. An unhandled effect reports "Internal
  error: nothing handles …".
- Every `WindowId` needs a menu entry + shortcut.
- v6 rule for shared hub files (`command.rs`, `state.rs`, `app.rs`,
  `actions.rs`, `main_window.rs`): additive edits only (new variants and
  arms appended), logic in new files.

## PSI (in progress)
`daedalus-psi-core` public surface (branch `v6/1-psi-core`):
| Item | Meaning |
|---|---|
| `PsiFile` | text + element arena for one file |
| `PsiElement` | `u32` id into the arena |
| `PsiKind` | normalized kind (`File`, `Module`, `Function`, `Method`, `Class`, `Struct`, `Enum`, `Interface`, `Impl`, `Field`, `Variable`, `Parameter`, `Import`, `Block`, `Call`, `Identifier`, `StringLiteral`, …; see `kind.rs` on `v6/1-psi-core`) next to the grammar's raw kind |
| `TextRange` | byte range |
| `PsiFile::{element_at, identifier_at, ancestors, children, named_descendants, symbols, errors, accept}` | queries; `accept` walks with a `PsiVisitor` |
| `PsiScope` | bindings and `lookup` |
| `select::{extend_selection, SelectionStack}` | Extend/Shrink Selection |
| `lexical::build` | PSI for files without a grammar |

Parser, index and resolve APIs are being written; inject, inspections and
refactor are planned. Refactorings must return `FileEdit` plans and go through
`Command::WriteFileEdits` (two-phase: closed files first, then open tabs).

## AI (in progress)
`daedalus-ai` (branch `v6/4-ai`):
| Module | Contract |
|---|---|
| `endpoint` | accepts only `127.0.0.1`, `::1`, `localhost` |
| `runtime::Client` | list models, streamed chat, cancel; refuses non-local endpoints; HTTP via system `curl` started with `lsp::tool_command` |
| `psi_context` | bounded editor context (selection, enclosing symbol, diagnostics), privacy-aware |
| `prompt` | message builders for Ask, Explain Selection, Explain Error |
| `evals` | prompt sets scored by simple checks; bin `daedalus-ai-eval` |

The UI reaches AI only through new `Command`/effect pairs (planned), so the
network call runs in the app shell like every other effect.

## Services (in progress)
- `services::supervisor`: supervised child processes (start timeout, watchdog,
  backoff, process-group kill).
- `services::passive_vfs`: read-only, project-contained file reads.
- Toolchain probe: planned shared function used by core and HUB Doctor.
