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
cargo run -p daedalus-app            # debug, sample project
cargo run -p daedalus-app -- <dir>   # open a project (a file opens its project root + the file)
cargo build --release                # ./target/release/daedalus
cargo clippy --all-targets -- -D warnings
cargo test
```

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

## Placeholders

Fake data is marked in code with `// placeholder: wired in milestone N`.
`grep -rn "placeholder:" crates` lists what is still stubbed.

## Fonts

Inter and JetBrains Mono are bundled under `crates/daedalus-ui/assets/fonts`
(SIL Open Font License 1.1; licence files alongside).
