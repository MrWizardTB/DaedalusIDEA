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
| 5 | The Java, Kotlin and Node debug adapters are placeholders. | services/dap.rs | open |
| 6 | Refactor › Move is a stub. | psi-refactor | open |
| 7 | `passive_vfs` is partial: jdtls imports Gradle builds when it starts. | services/passive_vfs.rs | fixed by #2: jdtls only starts on the Advanced path, with Gradle/Maven import and autobuild off |
| 8 | 21 starters have never been run (toolchains missing). | lang/starters.rs | open → starter test that skips missing toolchains |
| 9 | The workspace version still says 5.0.0-beta.2. | Cargo.toml | open → 6.0.0-alpha.1 |
| — | milestone7 `bookmarks_window_groups…` fails when run alone. | ui tests | already fixed (85509e0) |
