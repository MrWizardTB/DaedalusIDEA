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
cargo run -p daedalus-app            # debug
cargo build --release                # ./target/release/daedalus
cargo clippy --all-targets -- -D warnings
cargo test
```

Dev switches (for layout checks):

* `DAEDALUS_WINDOW_SIZE=1440x900` — force the window size after start-up
  (useful when the window manager auto-maximises).
* `DAEDALUS_PPP=1` — pin pixels-per-point, so 1 point = 1 pixel on scaled displays.

## Placeholders

Fake data is marked in code with `// placeholder: wired in milestone N`.
`grep -rn "placeholder:" crates` lists what is still stubbed.

## Fonts

Inter and JetBrains Mono are bundled under `crates/daedalus-ui/assets/fonts`
(SIL Open Font License 1.1; licence files alongside).
