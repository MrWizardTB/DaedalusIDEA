# 01. PRD: Daedalus 6

Status line convention for every v6 page: each section says **planned**,
**in progress** (being built on a `v6/*` branch, not merged) or **shipped**
(merged into the release branch). Nothing in v6 is released yet; the current
release line is 5.0.0-beta.2 (`Cargo.toml`, `[workspace.package]`).

## Problem
Daedalus 5 is one native Rust (egui) IDE platform (DaedalusIDEA) that builds
14 editions from `packaging/editions.tsv`. Its code insight is split between
tree-sitter queries (`daedalus-lang`: syntax, outline, index, `ls_nav`), the
bundled `daedalus-ls` and external language servers. Each feature walks the
syntax tree its own way, so navigation, rename, intentions and inspections do
not share one model. Helper processes (LSP, DAP) can hang or die without a
clear recovery, and the brand still uses the old labyrinth-D mark.

## Goals
| # | Goal | Status |
|---|---|---|
| G1 | **PSI engine**: one program-structure model (`crates/psi`) that parsing, indexing, resolve, injected languages, inspections and refactorings all use | in progress (`v6/1-psi-core`) |
| G2 | **Services hardening**: supervised language servers and debug adapters, a passive (read-only) project VFS, an ordered Run console, a toolchain probe shared with HUB Doctor | in progress (`v6/3-services`) |
| G3 | **Local AI layer**: opt-in, off by default, local models only (`crates/ai/daedalus-ai`), with a model studio and evals outside the app | in progress (`v6/4-ai`) |
| G4 | **New brand**: the Labyrinth Tile in the app, the app icons and every release repo | in progress (`v6/5-brand`) |

## Non-goals
- No cloud AI, no account, no telemetry. "No cloud AI · local models only,
  opt-in · no tracking" is the product rule.
- No new editions, no plugin API change, no change to the crate direction
  (app → ui → core → services → lang).
- No new crates.io dependencies beyond the approved list in `docs/INDEX.md`.

## Users
Developers using one Daedalus edition offline; students in Daedalus Academy
(the AI layer is not part of the Academy edition unless decided later:
*decision*); maintainers who build all editions from this repo.

## Success criteria
- Every v6 crate builds in every edition build and keeps
  `tests/edition_isolation.rs` and `tests/architecture.rs` green.
- PSI: Extend Selection, outline and Find Usages give the same results as v5
  on the existing tests, then replace their tree-walking code.
- Services: a killed or hung language server is restarted with backoff and the
  user sees one clear message; opening a project never executes project code
  (`daedalus-core/tests/passive_open.rs`).
- AI: with `[ai] enabled = false` (default) the IDE makes no AI request at all;
  with it on, only loopback addresses are accepted.
- Brand: no old-mark asset left in the app, icons or release repos.
