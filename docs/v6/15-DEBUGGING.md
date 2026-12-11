# 15. DEBUGGING

## The IDE itself
- Run from source: `flock /tmp/daedalus-build.lock scripts/cargo-safe run -p daedalus-app`
  (add `--no-default-features --features edition-<slug>` for one edition).
- Isolated folders while debugging: set `DAEDALUS_CONFIG_DIR`,
  `DAEDALUS_DATA_DIR`, `DAEDALUS_CACHE_DIR` to a temp folder.
- No update traffic: `DAEDALUS_NO_UPDATE_CHECK=1`; a test feed:
  `DAEDALUS_UPDATE_FEED=<url>`.
- "Internal error: nothing handles …" means an effect has no arm in
  `app.rs::effect()`.
- Build killed without an error: `cargo-safe`'s memory cap was hit; build one
  crate (`-p`) or raise `CARGO_SAFE_MAX` carefully.
- Startup timing: `scripts/measure-startup` (X11).

## Language servers and debug adapters
Status of the v6 supervisor: **in progress**.
- A server that does not answer `initialize` in time, or stops answering a
  request, is stopped and restarted with exponential backoff (LSP: up to 5
  restarts in 3 minutes, then a stopped message; DAP: no restart).
- After the last restart the user gets one clear "stopped" message; where
  start/exit details are shown is being settled on `v6/3-services`.
- To reproduce outside the IDE, run the same server binary from PATH or the
  toolchain vault (`<data>/toolchains/bin`) with its stdio.

## PSI (planned tooling)
- Dump the PSI tree of a file in tests via `PsiFile::accept` with a printing
  `PsiVisitor`; compare against the tree-sitter tree when a kind maps wrongly.
- Errors in the parse are `PsiFile::errors()`; files without a grammar use the
  lexical fallback, so missing structure there is expected.

## AI (in progress)
- Nothing happens unless `[ai] enabled = true` in `config.toml`.
- "refused: not a local address" comes from `daedalus_ai::endpoint`; use
  `127.0.0.1`, `::1` or `localhost`.
- Check the model server with the same request `runtime` makes (system
  `curl` to the loopback endpoint); score prompts with `daedalus-ai-eval`.

## Icons and brand
- Wrong icon in a package: check `editions/<slug>/icons/` exists (the test
  `every_edition_has_its_images`), else packaging runs `make-icons.py` with
  the edition accent, or falls back to `editions/default/icons` when Pillow
  is missing.
- Regenerate: `python3 -I scripts/make-icons.py --editions`.
