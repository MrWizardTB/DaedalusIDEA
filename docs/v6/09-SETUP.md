# 09. SETUP

## Requirements
- Rust stable ≥ 1.95 (`rust-version` in `Cargo.toml`), edition 2024.
- Linux: the usual egui/eframe system libraries (X11/Wayland, OpenGL).
- Python 3 + Pillow for `scripts/make-icons.py`; plus cairosvg and fontTools
  (with brotli) for `scripts/make-brand.py`, which also needs the brand kit
  at `DaedalusIDEs/media/brand/kit`.
- Optional gates: `cargo-deny`, `cargo-audit` (`scripts/check` reports them
  as failed when missing).
- Sibling repo `../../AdditionalTools/DaedalusPlugins` (path dependency).
- AI layer (optional, in progress): a model server on this computer listening
  on a loopback address; nothing else.

## Build, run, test
```sh
export CARGO_TARGET_DIR=/home/daedalus/DaedalusIDEs/.shared-target/v6   # shared across worktrees
L="flock /tmp/daedalus-build.lock scripts/cargo-safe"
$L check -q                                    # whole workspace
$L run -p daedalus-app                         # all-languages build
$L run -p daedalus-app --no-default-features --features edition-python
$L test -q -p daedalus-ui                      # one crate
$L test -q -p daedalus-ui --lib icons::tests::logo_renders_both_cuts   # one test
flock /tmp/daedalus-build.lock scripts/check --quick                    # fmt + clippy (+ deny/audit)
scripts/build-editions rust go                 # release builds of chosen editions
```
`scripts/cargo-safe` runs cargo in a memory-capped systemd scope
(`CARGO_SAFE_MAX`, default 4500M). Never run two builds at once.

## Useful environment variables
`DAEDALUS_CONFIG_DIR`, `DAEDALUS_DATA_DIR`, `DAEDALUS_TOOLCHAINS_DIR`,
`DAEDALUS_CACHE_DIR` (folders), `DAEDALUS_NO_UPDATE_CHECK`,
`DAEDALUS_UPDATE_FEED` (updates).

## Icons and brand
```sh
python3 -I scripts/make-icons.py               # editions/default/icons
python3 -I scripts/make-icons.py --editions    # every edition + ui assets
python3 scripts/make-brand.py ../DaedalusRust/brand --slug rust
```
