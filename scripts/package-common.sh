#!/usr/bin/env bash
# Shared by package-linux and package-macos: version, paths, cargo runner.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP=daedalusIDEA
BIN=daedalus
APP_ID=dev.daedalus.IDEA
# Single source of truth: [workspace.package] version in Cargo.toml.
VERSION="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version *= *"\(.*\)"/\1/p' "$ROOT/Cargo.toml")"
DIST="$ROOT/dist"
mkdir -p "$DIST"

# Local builds go through cargo-safe (memory cap); CI has plain cargo.
cargo_build() {
    if [[ -z "${CI:-}" && -x "$ROOT/scripts/cargo-safe" ]]; then
        "$ROOT/scripts/cargo-safe" build --profile dist -p daedalus-app "$@"
    else
        cargo build --profile dist -p daedalus-app "$@"
    fi
}
