# 04. DATABASE (storage)

Daedalus has no server database. It stores files per edition (slug) under the
folders from `edition::Dirs` (`daedalus-lang/src/edition.rs`), as in v5.

## Where data lives (shipped, unchanged in v6)
| What | Where | Format |
|---|---|---|
| Settings | `<os config>/daedalus-<slug>/config.toml` (`DAEDALUS_CONFIG_DIR`) | TOML (`services::config::Config`, lenient load, atomic save, three-way merge between windows) |
| User themes, fonts | `<config>/themes/*.toml`, `<config>/fonts/` | TOML, TTF/OTF |
| Toolchains | `<data>/toolchains/` (`DAEDALUS_DATA_DIR`, `DAEDALUS_TOOLCHAINS_DIR`) | installed SDKs, checksum-verified |
| Local History | `<data>/history/`: `objects.git` (bare repo of blobs) + `index.db` | git objects + SQLite (rusqlite, bundled) |
| Academy progress | Academy edition data folder | SQLite (`daedalus-academy` store) |
| Cache | `<os cache>/daedalus-<slug>/` (`DAEDALUS_CACHE_DIR`) | scratch files, temporary data |
| Per project | `<project>/.daedalus/<slug>/` | run configs, bookmarks, breakpoints, profiles |
| Database tool window | user's own SQLite files / MySQL via the `mysql` CLI | read and query only on user action; no passwords in config |

## v6 additions
### PSI index
Status: **in progress** (`daedalus-psi-index`).
Per-file stubs (declarations, references) keyed by path and content version.
Whether stubs persist across sessions (and where: `<cache>/psi/` is the
natural place, since it can always be rebuilt) is *not decided*; until then the
index is in memory and rebuilt on open. It must be readable through the
passive VFS only.

### AI settings
Status: **in progress** (`v6/4-ai`).
A `[ai]` table in `config.toml`; `enabled = false` by default. It holds the
local endpoint and model name, never an API key for a cloud service. Prompts
and answers are not stored unless a later, explicit feature says so (planned:
none).

### Toolchain probe results
Status: **planned**. The probe is cheap and re-run on demand; results are not
persisted (HUB Doctor and Project Structure read a fresh probe).

## Rules
- Tests never write real user folders: `AppState::default()` keeps no history;
  paths are injected (`enable_history`, `enable_academy`).
- New stores go through `edition::Dirs` so editions stay isolated
  (`tests/edition_isolation.rs`).
