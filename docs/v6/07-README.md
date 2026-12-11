# 07. README: Daedalus 6 (in development)

Daedalus is a family of native IDEs written in Rust (egui): no JVM, no
Electron, offline from the first launch. This repo, DaedalusIDEA, is the
shared platform; each IDE is an *edition* (`packaging/editions.tsv`) built
with one Cargo feature, `edition-<slug>`. Releases live in the thin edition
repos, built by `.github/workflows/build.yml`.

## What v6 adds (none of it released yet)
| Area | What | Status |
|---|---|---|
| Code insight | PSI engine (`crates/psi`): one structure model for navigation, selection, resolve, injected languages, inspections, refactorings | in progress |
| Reliability | supervised language servers and debug adapters, read-only project open, ordered Run console, one toolchain probe for the IDE and HUB Doctor | in progress |
| AI | optional, local models only, off by default (`crates/ai/daedalus-ai`) | in progress |
| Brand | the Labyrinth Tile mark in the app, icons and release repos | in progress |

Product rule: **No cloud AI · local models only, opt-in · no tracking.**

## Build
```sh
export CARGO_TARGET_DIR=$PWD/target   # or the shared target dir
flock /tmp/daedalus-build.lock scripts/cargo-safe run -p daedalus-app            # all languages
flock /tmp/daedalus-build.lock scripts/cargo-safe run -p daedalus-app \
      --no-default-features --features edition-rust                               # one edition
scripts/check            # fmt, clippy -D warnings, tests, cargo-deny, cargo-audit
```
More: [[09-SETUP]], `docs/Packaging.md`, `docs/Editions.md`.

## Docs
[[01-PRD]] · [[02-DESIGN]] · [[03-ARCHITECTURE]] · [[04-DATABASE]] ·
[[05-API]] · [[06-AGENTS]] · [[08-PROJECT-IMPLEMENTATION]] · [[09-SETUP]] ·
[[10-FEATURE-DEVELOPMENT]] · [[11-AUTHENTICATION-SECURITY]] ·
[[12-MCP-CONNECTION]] · [[13-INTEGRATIONS]] · [[14-TESTING-QA]] ·
[[15-DEBUGGING]]

Licence: MIT OR Apache-2.0. Fonts and brand under their own licences
(`brand/README.md`).
