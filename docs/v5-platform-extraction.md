# DaedalusIDEA: one platform for the 13 IDEs (Step 3)

Status: **done** (5.0-alpha milestone 1), 2026-12-06. DaedalusIDEA (branch `v5`) builds
all 13 editions; `.github/workflows/build.yml` is the one release build, proven on
Daedalus Lite with a draft test release (same 7 files as 4.3.1); the 13 edition repos are
release repos on `v3` (made by `scripts/thin-edition`, `PLATFORM` = `v5`); HUB, Pad,
Learn, Agora and the site's keymap export build against `IDEs/DaedalusIDEA`. Branding:
only what the build embeds moved (`editions/<slug>/`: hero, icons, README); the full
`brand/` kits stay in each release repo. Below is the plan as written.

## The finding that shapes the plan

DaedalusRust is already the whole platform. Measured on `v4.3.1`:

- An edition is chosen at compile time by one feature, `edition-<slug>`, read from
  `packaging/editions.tsv` by `daedalus-lang/build.rs`. No feature = all languages.
- The Cargo window is already gated at run time like Gradle and Maven:
  `WindowId::in_edition()` → `edition::tool_window_mounted("cargo")`.
- `cargo check -p daedalus-app --no-default-features --features edition-web`
  (and `edition-lite`) **builds cleanly from DaedalusRust's own tree**.
- `release.yml` already takes an `editions` list (`"rust,go"`, `all`) and builds a
  matrix from `editions.tsv`.

The 12 edition repos are copies of that tree with the Cargo window's source deleted
(12 files) and a different default edition. Their shared code is byte-identical
(blob comparison at `v4.3.0`). So the extraction is mostly *deleting copies*, not
moving code.

## What differs per edition today

| Kind | Files | Where it goes |
|---|---|---|
| Default edition | `daedalus-app/Cargo.toml` `default = ["edition-<slug>"]`, `packaging/icons/EDITION`, `scripts/package-common.sh` `EDITION=`, `release.yml` default input | Edition repo: one `edition = "<slug>"` value |
| Cargo window trim | `core/cargo.rs`, `ui/windows/build/cargo.rs`, and the lines naming it in `command.rs`, `state.rs`, `lib.rs`, `actions.rs`, `main_window.rs`, `windows/mod.rs`, `windows/build/mod.rs`, `milestone8.rs`, `edition.rs`, `build.rs`; the `cargo` column in `editions.tsv` | Gone: the platform keeps the window, gated at run time (already the case) |
| Branding | `brand/`, `packaging/icons/`, `crates/daedalus-ui/assets/brand/hero.png` | Edition repo (or `editions/<slug>/` in the platform) |
| Words | `README.md`, `docs/INDEX.md`, `docs/REFERENCE.md`, `.run/*.run.xml` | Edition repo |
| Packaging | `scripts/package-windows.ps1` (edition default) | Platform, parameterised |

## Target layout

```
IDEs/DaedalusIDEA/                 the platform (today's DaedalusRust tree, minus "rust" defaults)
  crates/daedalus-lang             (as today)
  crates/daedalus-services         (as today)
  crates/daedalus-core             (as today)
  crates/daedalus-ui               (as today; hero.png per edition via include by slug)
  crates/daedalus-app              (as today; no default edition = all-languages dev build)
  crates/daedalus-history          v5, written once
  crates/daedalus-intentions       v5
  crates/daedalus-db               v5 (shared SQL / ER / grid)
  crates/daedalus-academy          v5 (feature "academy", lazy)
  editions/<slug>/                 brand + hero + README fragments, one folder per edition
  packaging/editions.tsv           the single edition table (with the Cargo column back for rust)
  .github/workflows/build.yml      reusable workflow: `workflow_call` with input `edition`
IDEs/Daedalus<Edition>/            thin release repo (keeps its GitHub releases and URLs)
  README.md, brand/ (or a pointer to editions/<slug>)
  .github/workflows/release.yml    on tag: uses DaedalusIDEA/.github/workflows/build.yml@<platform tag>
  PLATFORM                         the DaedalusIDEA tag this release builds (e.g. v5.0.0-alpha.1)
```

Why thin repos instead of one repo: every installed IDE, the website feed and HUB
download from `github.com/MrWizardTB/Daedalus<Edition>/releases`. Keeping the repos
as release shells keeps every URL, so nothing already installed breaks.

## How an edition release builds

1. Tag `v5.0.0-alpha.1` in DaedalusIDEA (one test + gates run, once).
2. In each edition repo: bump `PLATFORM`, tag `v5.0.0-alpha.1`. Its `release.yml`
   calls the platform's reusable workflow with `edition: <slug>` and
   `platform_ref: <PLATFORM>`; that checks out DaedalusIDEA at the tag, builds with
   `--no-default-features --features edition-<slug>`, overlays `editions/<slug>`
   branding, packages, and uploads to *this* repo's release.
3. A single script (`scripts/release-all <version>`) does step 2 for all 13.

Development: `cargo run -p daedalus-app --no-default-features --features edition-web`
from the platform checkout; no `[patch]` or git dependency is needed, because the
editions no longer contain code.

## Steps (5.0-alpha milestone 1)

1. **Freeze**: no feature work in edition repos from the start of the move (fixes go
   to DaedalusRust first, as now).
2. **Create DaedalusIDEA** from DaedalusRust `v3` with history (`git clone`, new
   remote). Remove the "rust" defaults: `default = []` in `daedalus-app`, `EDITION`
   required in packaging scripts.
3. **Move per-edition assets** into `editions/<slug>/` (brand, hero, icons, README
   fragment) from each edition repo at `v4.3.1`; `hero.png` chosen by slug in
   `build.rs`. Data/DevOps/Lite get their own hero here (art pending).
4. **Reusable workflow**: split `release.yml` into `build.yml` (`workflow_call`,
   inputs `edition`, `platform_ref`) and a 20-line caller. Prove it on one edition
   (Lite: smallest risk) with a pre-release tag before switching the rest.
5. **Thin the 12 repos + DaedalusRust**: one commit each removing `crates/`,
   `Cargo.*`, `deny.toml`, `scripts/` (except release helpers), adding `PLATFORM` and
   the caller workflow. DaedalusRust becomes a thin repo too.
6. **Gates once**: `scripts/check` in DaedalusIDEA builds and tests each edition
   feature in CI (matrix `edition: [web, java, …]`, `cargo check` + the edition test
   subset); full tests once with all-languages.
7. **Retire the port pipeline** (`git apply --3way` across 12 repos) and
   `scripts/make-edition`/`new-edition` (they copy trees); a new edition = a row in
   `editions.tsv` + `editions/<slug>/` + an empty release repo.

Rollback: the edition repos keep their full history; reverting the thinning commit
restores a self-contained repo at `v4.3.x`.

## Risks

- **Secrets**: the reusable workflow needs `PLUGINS_TOKEN` in DaedalusIDEA (or
  passed through `secrets: inherit`).
- **Branding drift**: every edition's `brand/` must be copied before the thinning
  commit; a checklist per repo (hashes of `brand/*` matched in `editions/<slug>/`).
- **HUB / Pad / Learn** clone DaedalusRust in their `release.yml` (see
  website-release memory): point them at DaedalusIDEA in the same change.
- **Workspace symlinks** (`DaedalusRust` → `IDEs/DaedalusRust` at the root) and
  docs paths: update with the move.

## Where the v5 crates land

| Crate | Depends on | Notes |
|---|---|---|
| `daedalus-history` | `daedalus-lang` | zstd blobs + SQLite index, written on save/refactor |
| `daedalus-intentions` | `daedalus-lang` (tree-sitter) | registry of `IntentionProvider`; LSP code actions merged in `core` |
| `daedalus-db` | `rusqlite` (+ MySQL client already in services) | grid/ER shared by Data, DevOps, PHP, Python, Java, C#, Web via feature |
| `daedalus-academy` | `daedalus-core`, `daedalus-history` | behind feature `academy`; nothing constructed until opened; Learn migration lives here |

Each is added once in DaedalusIDEA and reaches all 13 editions with the next platform tag.
