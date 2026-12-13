# 6.0.0-alpha.1 build report (2026-12-12)

Local only: nothing is pushed, tagged or published. Branch `feat/v6-psi-architecture`.
Release stages: alpha → beta → stable → release, each only after the user tries the one before.

## What is in it
- **Layout:** JetBrains-style `platform/`, `lang/` (+ `lang/psi/`), `academy/`, `products/<slug>`.
  `products/products.tsv` is the one edition table (`tests/products_manifest.rs` guards drift).
- **New IDEs:** zig (15), lua (16), functional (17, REPL window), embedded (20: Serial Monitor,
  Memory Map, Flash), db (21: connections, schema tree, console, result grid).
  Scripting is shown as "Daedalus Ruby" (slug unchanged, Lua moved to the lua edition).
- **New apps** (AdditionalTools, own repos): DaedalusWorkspace, DaedalusAPI, DaedalusDiff.
- **Daedalus LS 2.0:** 12 more tree-sitter grammars (C#, Ruby, Swift, Dart, SQL, YAML, Lua, Zig,
  Haskell, Elixir, OCaml, Clojure); external servers off the default path; opening a project runs
  nothing (rust-analyzer build scripts/proc macros closed).
- **Fixes and polish** (agent A): see `v6-bugs.md` (#1–17).
- **Brand:** new language logo set, product marks, v6 banners, splash screen.
- **HUB** (`v6/layout`): lists Workspace, API, Diff (`tools::STANDALONE`); Doctor checks for the
  new editions.
- **Release shells (local git only, no GitHub repo yet):** IDEs/DaedalusZig, DaedalusLua,
  DaedalusFunctional, SpecializedTools/DaedalusEmbedded, DaedalusDB. `PLATFORM` = v6.0.0-alpha.1.
- **Site** (`web/site` v6-brand, synced into `web/pages`, not committed there): the 8 products as
  "Coming in 6.0", language logos, v6 banners, /v6/ page. `updates.json` is byte-identical.

## Gates
| Gate | Result |
|---|---|
| `scripts/check` (fmt, clippy -D warnings, tests, deny, audit) | ok at 8ef6791 (agent A, includes 258e674); feat = ec3ea5f + dc09a5c (script fix) |
| `scripts/check --edition` embedded, db, zig, lua, functional | ok at ec3ea5f |
| `scripts/check --edition` web, rust, academy | ok (agent A) |
| `scripts/build-editions` | all 19 built (release) at 7794169 |
| API / Diff / Workspace clippy + tests | ok: 12 / 7 / 15 tests |
| HUB clippy + tests | ok (dda9fc2) |
| Site lint, tsc, build | ok |
| Launch smoke test | 3 apps + 19 IDEs started, no panics; memory limits 14 open at once |

## Open
- Java/Kotlin/Node debugging: a clear "not available" message only, no adapter.
- Move refactor: destination file must exist; no glob/alias imports or cross-crate moves.
- PSI `convert.rs` not extended to the 12 new grammars (navigation there is name-based).
- `products/{zig,lua,functional}/hero.png` are placeholders.
- Lite grew to ~90 MB with every grammar.
- Not tested with hardware: serial and flashing. psql/mysql not run against a live server.
- Workspace has no undo.
- GitHub repos for the 8 new products, tags, release and feed: waiting for the user's OK.
