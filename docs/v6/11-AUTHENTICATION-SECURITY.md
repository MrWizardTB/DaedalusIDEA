# 11. AUTHENTICATION & SECURITY

## Authentication
Status: **shipped (none needed)**. Daedalus has no accounts, sign-in or
licence keys. Git credentials stay with the system git CLI (network
operations go through `git`; libgit2 is built without TLS/SSH). MySQL
passwords are never written to `config.toml` (passed via `MYSQL_PWD` for one
call). v6 adds no authentication: the AI layer talks only to a local model
server and stores no cloud keys.

## Security rules (shipped, kept in v6)
- **Never run project code without an explicit user action** (Run, Debug,
  Build, terminal). Servers started on open come from PATH, the toolchain
  vault or the bundled `daedalus-ls`, never from the project
  (`lsp::tests::never_runs_servers_from_the_project`).
- Child processes only via `lsp::tool_command` (edition env, no shell).
- Downloads (toolchains, updates) are https-only and checked against the
  publisher's SHA-256/SHA-512; updates against the release `SHA256SUMS.txt`.
- `unsafe` is forbidden (`unsafe_code = "forbid"`); dependencies limited to
  the approved list; `cargo-deny` + `cargo-audit` in `scripts/check`.
- Files: regular files only, bounded reads, symlink-aware saves, atomic
  config writes.

## v6 hardening
| Item | Rule | Status |
|---|---|---|
| Passive VFS | everything done on project open reads through `services::passive_vfs`: no write, create, exec or spawn; paths leaving the project refused. `build.rs`, `postinstall`, `setup.py`, `gradlew`, Makefiles, `.envrc` are plain text | in progress |
| Supervisor | helpers in their own process group; whole group killed on stop/crash/exit; bounded restarts | in progress |
| AI endpoint | `daedalus_ai::endpoint` accepts only `127.0.0.1`, `::1`, `localhost`; `runtime::Client` refuses anything else; off by default | in progress |
| AI context | only what `daedalus_ai::psi_context` builds (bounded editor context, described there as privacy-aware); which files may never be included is to be settled in review | in progress |
| PSI | parsing is pure (no I/O); index reads via the passive VFS | in progress |

## Privacy
No telemetry, no tracking, no cloud AI. The update check (one HTTPS GET of the
public feed) can be turned off (`updates.check_on_start`,
`DAEDALUS_NO_UPDATE_CHECK`).
