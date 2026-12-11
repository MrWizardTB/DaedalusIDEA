# 03. ARCHITECTURE

Base: `docs/Architecture.md` and `docs/INDEX.md`. v6 keeps the one-way crate
direction and adds crates below or beside it.

```
daedalus-app ──► daedalus-ui ──► daedalus-core ──► daedalus-services ──► daedalus-lang
                                      │                   ▲                    ▲
                                      ├──► daedalus-ai ───┘ (opt-in)           │
                                      └──► crates/psi/* ───────────────────────┘ (tree-sitter)
```
(The exact links of PSI and AI into core are being settled on their branches.)

## PSI engine (`crates/psi`)
Status: **in progress** (`v6/1-psi-core`; core crate written, others started).

| Crate | Role | Status |
|---|---|---|
| `daedalus-psi-core` | data model: `PsiFile` (text + element arena), `PsiElement` (`u32` id, normalized `PsiKind`, raw grammar kind, `TextRange`, parent/children, name), queries (`element_at`, `identifier_at`, `ancestors`, `symbols`, `errors`, visitor), `PsiScope`, extend-selection, lexical fallback for files without a grammar. No I/O, no dependencies | in progress |
| `daedalus-psi-parser` | builds `PsiFile` from tree-sitter trees per language | in progress |
| `daedalus-psi-index` | per-file stubs (declarations, references) for project-wide lookups | in progress |
| `daedalus-psi-resolve` | name resolution on scopes + index | in progress |
| `inject` | injected languages (HTML in PHP, SQL in strings, …) as nested PSI files | planned |
| `inspections` | checks over PSI producing diagnostics + quick fixes | planned |
| `refactor` | rename/move/extract planned as `FileEdit` sets, applied through the existing two-phase `WriteFileEdits` path | planned |

Rule: PSI crates hold no UI and no application state; edits leave PSI only as
plans that core applies (one undo step per file, as `replace_ranges` today).

## Services hardening (`daedalus-services`, `daedalus-app`)
Status: **in progress** (`v6/3-services`).
- `services::supervisor`: start timeout, request watchdog, restart with
  exponential backoff (language servers: up to 5 per 3 minutes; debug adapters:
  no restart), whole process group killed on stop, crash or IDE exit. App side:
  `lsp_supervisor.rs`, `debug_adapter.rs`. Children still only via
  `lsp::tool_command`.
- `services::passive_vfs`: the read-only file API used for everything done on
  project open (detection, branch, bookmarks, indexing). No write/exec/spawn;
  refuses paths leaving the project. End-to-end test
  `daedalus-core/tests/passive_open.rs`.
- Ordered console: Run output lines keep their stdout/stderr order — planned on
  the same branch.
- Toolchain probe: one probe of installed SDKs/tools reused by Project
  Structure › SDKs and HUB Doctor (`DaedalusHUB/src/doctor.rs`) — planned.

## Local AI layer (`crates/ai/daedalus-ai`, `ai/`)
Status: **in progress** (`v6/4-ai`).
- `endpoint` (loopback-only guard), `runtime` (list models, streamed chat,
  cancel; HTTP through system `curl` via `lsp::tool_command`), `psi_context`
  (bounded editor context), `prompt` (Ask / Explain Selection / Explain
  Error), `evals` + bin `daedalus-ai-eval`.
- Depends on `daedalus-services` only; no UI, no `AppState`.
- `ai/model-studio` (scripts to prepare local models) and
  `ai/datasets-evals` (JSONL prompt sets, e.g. `coding-basics.jsonl`) live
  outside the app build.

## Invariants (unchanged from v5)
- `daedalus-ui` never touches files, processes or the network
  (`tests/architecture.rs`).
- Every effect from `AppState::apply` has a handler in `app.rs::effect()`.
- Edition isolation: `edition::Dirs`, `lsp::tool_command`,
  `edition::project_file` (`tests/edition_isolation.rs`).
- Never run code from the opened project without an explicit user action.
