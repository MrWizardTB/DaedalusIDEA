# daedalusIDEA

A desktop IDE in Rust (eframe/egui), designed to match the *daedalusIDEA*
canvas artboards.

## Layout

| Crate | Purpose |
|---|---|
| `crates/daedalus-core` | Project model, rope-backed editor buffer, command bus, `AppState` reducer (later: LSP, VCS, debug, build) |
| `crates/daedalus-ui` | egui views — one file per window under `src/windows/`, theme, icons, action table |
| `crates/daedalus-app` | `daedalus` binary: eframe wiring, keymap dispatch, effects, settings |

Every window is a stateless function over `AppState`; every action (menu,
toolbar, shortcut, Search Everywhere) is a `Command` pushed on the
`CommandBus` and applied once per frame by `AppState::apply` or the app's
effect handler.

## Build & run

```sh
cargo run -p daedalus-app            # debug, starts on the Welcome screen
DAEDALUS_SAMPLE=1 cargo run -p daedalus-app   # the placeholder sample project
cargo run -p daedalus-app -- <dir>   # open a project (a file opens its project root + the file)
cargo build --release                # ./target/release/daedalus
cargo clippy --all-targets -- -D warnings
cargo test
```

On a machine with little RAM, build through `scripts/cargo-safe` (same
arguments as `cargo`). It runs cargo in a memory-capped systemd scope, so a
heavy link fails on its own instead of the desktop session being killed.
`.cargo/config.toml` limits builds to 2 jobs, and debug builds keep only line
tables.

End-to-end LSP check against a real rust-analyzer (slow, so ignored by default):

```sh
cargo test -p daedalus-app -- --ignored
```

Frame-time check (10,000-line file, must stay under 16 ms per frame):

```sh
cargo test --release -p daedalus-ui --test editor_perf -- --nocapture
```

Dev switches (for layout checks):

* `DAEDALUS_WINDOW_SIZE=1440x900` — force the window size after start-up
  (useful when the window manager auto-maximises).
* `DAEDALUS_PPP=1` — pin pixels-per-point, so 1 point = 1 pixel on scaled displays.
* `DAEDALUS_SHOW="Search Everywhere"` — open a window (by title) at start-up.
* `DAEDALUS_CONFIG_DIR=/some/dir` — use another settings directory.
* `DAEDALUS_RUN=1` — start the project's run configuration after opening it.

## Settings

Saved as TOML in `$XDG_CONFIG_HOME/daedalusIDEA/config.toml` (Linux,
default `~/.config`), `~/Library/Application Support/daedalusIDEA` (macOS) or
`%APPDATA%\daedalusIDEA` (Windows). An unreadable file is moved to
`config.toml.bak` and defaults are used.

## Run configurations

Stored per project in `<project>/.daedalus/run.toml` and edited in
Run → Edit Configurations…. Projects without the file get configurations
detected from Cargo, Gradle, Maven, npm, Go or uv.

## Languages

Highlighting (tree-sitter) for Rust, Kotlin, Java, Python, TypeScript,
JavaScript, Go, C, C++, Shell, JSON, TOML and Markdown. Each language
starts its language server when the project or an opened file needs it:
rust-analyzer, kotlin-language-server, jdtls, basedpyright / pyright /
pylsp / ruff, typescript-language-server, gopls, clangd,
bash-language-server, vscode-json-language-server, taplo and marksman.
A missing server is reported once in the status bar with an install hint.

## Code insight

* Completion pops up while typing (Settings › Editor › Code Completion)
  and on Ctrl+Space; ↑/↓ choose, Enter/Tab insert, Esc closes.
* Ctrl+P parameter info, mouse hover for documentation, Ctrl+B or
  Ctrl+click to go to the declaration.
* With a language server the answers come from it; without one, from
  keywords, the project's symbol index and words in the file.

## Version control

The Git tool window (Alt+9, Ctrl+K) shows the log of all branches, the
changed files and the commit form (Amend, Sign off, pre-commit hook).
Status, log and commit use libgit2; Pull, Push, Fetch and Clone run the
`git` command so your credential helper and SSH agent are used (it never
prompts for a password). Ctrl+D compares the current file with HEAD.
The **Stash** tab stashes local changes (optionally untracked files) and
applies, pops or drops stashes; the **Remotes** tab adds remotes, changes
their URLs, fetches and removes them.

## Labyrinth settings

Settings › Labyrinth is passed to every run as environment variables —
`DAEDALUS_MAZE_ENGINE` (`thread-solver`, `prim`, `kruskal`),
`DAEDALUS_GRID_WIDTH`, `DAEDALUS_GRID_HEIGHT`, `DAEDALUS_SHOW_DEAD_ENDS`
and `DAEDALUS_HIGHLIGHT_PATH` (`1`/`0`); a configuration's own variables
win. *Re-run on save* runs the last configuration again after a save, once
something has been run in the session.

## Bookmarks

F11 toggles a bookmark, Ctrl+Shift+0-9 sets a numbered one and Ctrl+0-9
jumps to it. Saved in `<project>/.daedalus/bookmarks.toml`.

## Tool windows

| Window | Opens with | What it does |
|---|---|---|
| Structure | Alt+7 | Outline of the current file (tree-sitter); click to jump |
| Database | Ctrl+Alt+D | SQLite files in the project: tables, columns, run SQL (bundled rusqlite) |
| Gradle | Ctrl+Alt+G | `gradle tasks` of the project, dependencies and plugins; double-click runs a task |
| Maven | Ctrl+Alt+M | What `pom.xml` declares (coordinates, Java release, dependencies, plugins, modules) and the lifecycle phases; double-click runs one with `./mvnw` or `mvn` |
| Profiler | Alt+8, Run › Profile | Samples the running program from `/proc` (CPU, memory, threads); JVM programs also get `jcmd` thread dumps and heap usage |
| Debugger | Alt+5, Shift+F9 | Debug Adapter Protocol: `gdb -i=dap` (gdb 14+) or `lldb-dap` for Rust/C/C++/Go, `debugpy` for Python. F9 resume, F8/F7/Shift+F8 step, Ctrl+F8 or a gutter click toggles a breakpoint |
| Plugins | Ctrl+Alt+Shift+P, Tools › Plugins… | Every integration above with what was found on this machine (path and version). Missing ones show their install command: **Install** types it into a new Terminal tab (press Enter to run it), **Copy** copies it. Language servers and debug adapters can be disabled; the choice is saved in `config.toml` (`[plugins] disabled = [...]`). |

## Icons

`crates/daedalus-ui/assets/icons` holds the daedalusIDEA icon pack: `ui/`
stroke icons (rasterized with resvg and tinted to the theme) and
`languages/` file-type badges used in the project tree, editor tabs and the
Plugins window.

## Placeholders

Fake data is marked in code with `// placeholder: wired in milestone N`.
`grep -rn "placeholder:" crates` lists what is still stubbed.

## Fonts

Inter and JetBrains Mono are bundled under `crates/daedalus-ui/assets/fonts`
(SIL Open Font License 1.1; licence files alongside).
