# 08. PROJECT IMPLEMENTATION

Plan for v6, by workstream. Each runs on its own branch in its own worktree;
the integrator merges them into the v6 line. The order and milestones below are a **proposal**; the integrator decides.

| Order | Branch | Delivers | Status |
|---|---|---|---|
| 1 | `v6/5-brand` | Labyrinth Tile (`Icon::Logo`/`LogoMono`, `make-icons.py`, `make-brand.py`, edition icons, `brand/`), these docs, root `CLAUDE.md`; release repos and website on local `v6-brand` branches | in progress |
| 2 | `v6/3-services` | `services::supervisor` + app `lsp_supervisor.rs` (committed), `services::passive_vfs`, ordered console, toolchain probe; HUB `v6/doctor` uses the probe | in progress |
| 3 | `v6/1-psi-core` | `daedalus-psi-core` (written), `-parser`, `-index`, `-resolve` | in progress |
| 4 | `v6/4-ai` | `daedalus-ai` (endpoint, runtime, psi_context, prompt, evals), `ai/model-studio`, `ai/datasets-evals` | in progress |
| 5 | later | PSI `inject`, `inspections`, `refactor`; moving Extend Selection, outline, Find Usages, intentions onto PSI | planned |

Brand merges first because it touches only assets and the `Icon` enum; PSI and
AI merge after services since both use `lsp::tool_command` and the passive VFS.

## Milestones
- **M1 — merged foundations**: all four branches merged, `scripts/check`
  green in the all-languages build and in at least the `rust`, `web` and
  `academy` edition builds. Status: planned.
- **M2 — PSI in use**: Extend/Shrink Selection and outline run on PSI with the
  v5 tests unchanged. Status: planned.
- **M3 — AI usable**: Ask / Explain Selection / Explain Error against a local
  model server, behind `[ai] enabled`. Status: planned.
- **M4 — 6.0.0 prerelease** in all edition repos (brand `v6-brand` branches
  merged there first). Status: planned.

## Release mechanics (unchanged)
Edition repos are release-only (README, `brand/`, `PLATFORM`, `release.yml`);
binaries are built by DaedalusIDEA's `build.yml`. The website
(`web/site`) drives downloads and the update feed per product (`released`).
