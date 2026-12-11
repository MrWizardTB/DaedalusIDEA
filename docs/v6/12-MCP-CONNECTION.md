# 12. MCP CONNECTION

Status: **planned — not part of the v6 workstreams.** Nothing in the v6
branches implements MCP. This page records the constraints any MCP work must
keep, updated for the v6 AI layer. (v3's proposal: `docs/v3/12. MCP Connection.md`.)

## Today
Agents work on the repos, not inside the IDE: `CLAUDE.md`, `docs/INDEX.md`,
`graphify-out/graph.json`, `scripts/cargo-safe` (see [[06-AGENTS]]).

## If Daedalus becomes an MCP server (planned, not scheduled)
- stdio or loopback only; off by default (Settings), per edition.
- Read tools first: open files, unsaved buffer text, problems, PSI symbols at
  a position (once PSI lands).
- Anything that runs code (run configs, tasks) asks in the IDE first, as every
  user action does today.
- Transport in `daedalus-app`; requests become `Command`s; edition boundary
  respected (an edition exposes only its languages and windows).

## If the AI layer becomes an MCP client (planned, not scheduled)
- Only to MCP servers the user adds, on this computer; each one approved once,
  revocable; same loopback guard as `daedalus_ai::endpoint`.
- No remote MCP servers: that would break "no cloud AI".
