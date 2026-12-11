# 06. AGENTS

How AI coding agents (Claude Code and similar) work on this repo. The in-app
AI layer is in [[03-ARCHITECTURE]] and [[12-MCP-CONNECTION]].

## Read first
1. `CLAUDE.md` at the repo root (commands, rules).
2. `docs/INDEX.md`: crate map, hub types, approved dependencies, invariants,
   critical changes. Use `graphify query|explain|path` on
   `graphify-out/graph.json` before grepping.
3. The v6 page for the area you touch (this folder).

## Working rules (v6, several agents in parallel)
- Each agent works in its own git worktree on its own `v6/<n>-<topic>` branch;
  never in the main checkout or another agent's worktree.
- One build at a time on a 7.5 GB machine:
  `CARGO_TARGET_DIR=…/.shared-target/v6 flock /tmp/daedalus-build.lock scripts/cargo-safe <args>`.
  Prefer `check -q` and `test -q -p <crate>`; `scripts/check --quick` once at the end.
- Shared hub files: small additive edits only; logic in new files you own.
- Only approved dependencies; HTTP via system `curl` through
  `lsp::tool_command`; `unsafe` is forbidden.
- Stubs are marked `// STUB(v6):` and listed in the hand-off report.
- Commits as `daedalus <daedalus@localhost>`; never push, tag or rebase
  others' branches; never use `git stash` (shared between worktrees).
- `docs/INDEX.md` is edited only by the brand/docs agent or the integrator;
  other agents report an "INDEX rows" section instead.

## v6 agent split
| Agent | Branch | Area |
|---|---|---|
| A1 | `v6/1-psi-core` | `crates/psi` |
| A3 | `v6/3-services` (+ HUB `v6/doctor`) | supervisor, passive VFS, console, toolchain probe, HUB Doctor |
| A4 | `v6/4-ai` | `crates/ai/daedalus-ai`, `ai/` |
| A5 | `v6/5-brand` | brand, these docs, release-repo `brand/` |
| Integrator | — | merges the branches, flips Status lines, updates INDEX |
