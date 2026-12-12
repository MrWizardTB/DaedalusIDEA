# v6 bug list (6.0.0-alpha.1 baseline, 2026-12-11)

Baseline: `feat/v6-psi-architecture` with `academy-rust-chapters` merged.
- `scripts/check`: format, clippy `-D warnings`, tests, deny and audit are all ok.
- `scripts/build-editions`: all 14 editions build (dist profile).
- Smoke launch: each edition ran for 6 s with fresh config, cache and data dirs. None panicked or logged an error.
- GitHub: no open issues in IDEA, the 13 edition repos, HUB or Pad.

| # | Bug | Where | Status |
|---|-----|-------|--------|
| 1 | `build-editions` and the package scripts ignored `CARGO_TARGET_DIR`. With a shared target dir every edition failed at `cp target/dist/daedalus`. | scripts/build-editions, package-* | fixed |
| 2 | **Security:** opening a Rust project starts rust-analyzer with `checkOnSave: true` and its defaults `cargo.buildScripts.enable` and `procMacro.enable` set to true. That runs the project's `build.rs` and proc macros without a user action. | services/lsp.rs `initialization_options` | fixed (Daedalus LS 2.0, branch v6a/ls2-languages): external servers are off by default; the Advanced "Use a server already on PATH" path passes `cargo.buildScripts.enable=false`, `procMacro.enable=false`, `checkOnSave=false` (test `passive_open::rust_analyzer_never_runs_build_scripts`) |
| 3 | Settings tells users to install clangd, jdtls, kotlin-lsp and marksman themselves. | core/plugins.rs | fixed (Daedalus LS 2.0): every language row is "(Daedalus LS)", built in; no install hints |
| 4 | 12 languages have no parser, so they get only keyword and word completion: C#, Ruby, Swift, Dart, SQL, YAML, Lua, Zig, Haskell, Elixir, OCaml and Clojure. | lang/syntax.rs `has_grammar` | fixed (Daedalus LS 2.0): 12 bundled tree-sitter grammars, outline, builtin tables; `tests/ls_matrix.rs` |
| 5 | The Java, Kotlin and Node debug adapters are placeholders. | services/dap.rs | fixed as "not available" (b17b3e3): no JVM or js-debug adapter is bundled or on PATH here, and js-debug needs a TCP + child-session client, so nothing fake was built. `debug_unavailable(cfg)` says so before the click: Gradle/Maven/npm, and shell commands that start a tool from PATH (`node`, `java`, `cargo`, `ruby`, …) or a `.sh` script, which went to gdb; a shell config is debuggable only as a path to a program or a `.py` script (b6f6b99). The title-bar Debug button is dimmed and explains why. `python3 main.py --args` now uses debugpy. |
| 6 | Refactor › Move is a stub. | psi-refactor | fixed (8bfd842): Refactor › Move… (F6) for Rust, Python and JS/TS moves a top-level item to an existing file. It fixes imports in the source, the destination and indexed importers, and works by module path and name, so the plan is marked heuristic. The destination must exist. Not handled: glob imports, aliased `import a as b`, require() and other crates. |
| 7 | `passive_vfs` is partial: jdtls imports Gradle builds when it starts. | services/passive_vfs.rs | fixed by #2: jdtls only starts on the Advanced path, with Gradle/Maven import and autobuild off |
| 8 | 21 starters have never been run (toolchains missing). | lang/starters.rs | fixed (5790af3): `services/tests/starters_run.rs` creates every starter and runs it if its toolchain is on PATH. The gated offline subset ran 16 commands here and all passed; no starter needed a fix. `starters_run_all` (`--ignored`) includes the network starters; it was not run here. Embedded starters skip when their cross compiler, SDK (`$ENV{PICO_SDK_PATH}`, `$ENV{IDF_PATH}`) or ninja is missing (1e160e2). |
| 9 | The workspace version still says 5.0.0-beta.2. | Cargo.toml | open → 6.0.0-alpha.1 |
| — | milestone7 `bookmarks_window_groups…` fails when run alone. | ui tests | already fixed (85509e0) |

## Found while hunting (agent A, 2026-12-12)

| # | Bug | Where | Status |
|---|-----|-------|--------|
| 10 | Opening another project (File › Open, Welcome recent) threw away unsaved tabs, left the old program running and orphaned a live debug adapter. | core/state.rs `OpenProject` | fixed (9f49453): refused while tabs are modified (like Close Project); `leave_project()` stops run + debug and drops popups tied to old files |
| 11 | Shell run configurations such as `node app.js` or `java Main.java` started gdb on the interpreter; `python3 main.py --x` did not use debugpy. | core/debug_state.rs | fixed (b17b3e3) |
| 12 | Debug ran a configuration's before-launch steps (a whole build) before it said the configuration could not be debugged. | core/debug_state.rs `start_debug` | fixed (b17b3e3) |
| 13 | A global F-key shortcut also fired with Shift/Alt held (egui ignores extra modifiers), so a plain F6 would have swallowed the editor's Shift+F6 Rename. | app.rs `handle_input` | fixed (8bfd842, b6f6b99): `actions::may_fire`, function keys need an exact Shift/Alt; test `function_keys_need_exact_shift_and_alt` |
| 14 | New Project (open in this window) and Academy Try it also closed every tab without checking for unsaved edits. | core/state.rs wizard, academy_state.rs | fixed (b6f6b99): New Project opens in a new window then; Try it refuses |
| 15 | Welcome avatars: initials in the light theme were near-black on dark fills. | ui welcome.rs | fixed (b6f6b99): the ink is chosen by contrast |
| 17 | `debug_unavailable` kept an unreachable `_ => None` arm after the new catch-all (clippy error in the academy edition). | core/debug_state.rs | fixed (32d91d8) |
| 16 | Several core tests for AI and the debugger failed under `scripts/check --edition academy`, where those commands do not exist. | core ai_state/debug_state tests | fixed (edu guards; feat made the same AI fix) |
| — | ui `milestone8::structure_lists_members_and_jumps` fails when run as `-p daedalus-ui` alone (no Kotlin grammar without the app's features), and passes in `scripts/check`. | ui tests | open; not caused by this branch, but not checked against the baseline |

## Gates (agent A, 2026-12-12, at 8ef6791 = feat 258e674 merged)

- `scripts/check`: format, lints, tests, licences and audit all ok.
- `scripts/check --edition web`, `--edition rust` and `--edition academy`: lints and tests ok.
- Visual check by hand: only the web edition (dark and light, main window and Welcome) on a private Xvfb display; the other editions were not launched.
