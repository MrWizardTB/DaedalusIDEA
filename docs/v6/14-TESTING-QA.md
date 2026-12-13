# 14. TESTING & QA

## Gates (shipped)
`scripts/check`: rustfmt (edition 2024) on every `.rs` under `crates/`,
clippy `--all-targets -D warnings`, the test suite, `cargo-deny`,
`cargo-audit`. `--quick` skips tests. CI (`.github/workflows/ci.yml`) runs the
same per edition.

## Key existing tests
| Test | Guards |
|---|---|
| `daedalus-core/tests/architecture.rs` | crate direction; ui never does I/O |
| `daedalus-core/tests/edition_isolation.rs` | edition folders, child env, project files |
| `daedalus-lang` `edition::tests::every_edition_has_its_images` | every edition has `hero.png` and `icons/daedalus-256.png`, `.ico`, `.svg` |
| `daedalus-ui/tests/milestone6.rs` | layout at 1440×900 and 1280 px |
| `daedalus-ui/tests/editor_perf.rs` | 10k-line scroll < 16 ms (release) |
| `every_window_is_in_the_menu` | every `WindowId` has a menu entry + shortcut |
| `lsp::tests::never_runs_servers_from_the_project` | no project-supplied servers |

## v6 additions
| Area | Tests | Status |
|---|---|---|
| Brand | `icons::tests::logo_renders_both_cuts` (both cuts render, centre open, no tile, small-cut threshold); `every_edition_has_its_images` still passes with the new icons | in progress (passing on `v6/5-brand`) |
| Services | supervisor unit tests (timeouts, backoff, group kill); `daedalus-core/tests/passive_open.rs` (opening a project runs nothing) | in progress |
| PSI | unit tests per crate; parity tests: PSI-based Extend Selection / outline give the v5 results | in progress / planned |
| AI | endpoint guard rejects non-loopback hosts; prompt builders; `daedalus-ai-eval` over `ai/datasets-evals/*.jsonl` (needs a local model, so not in CI) | in progress |

## Manual QA before a v6 prerelease (planned)
- Launch the all-languages build and three editions; check title bar, Welcome
  and empty-editor marks at 1× and 2× scale (small cut at ≤ 32 px).
- Install packages on Linux/macOS/Windows and look at the desktop/dock/taskbar
  icons (16/32 px use the small cut, also inside the `.ico`).
- Kill a language server process: one message, automatic restart.
- AI off: no request leaves the IDE (watch with a packet capture or the
  model server's log). AI on with a non-local endpoint: refused.
