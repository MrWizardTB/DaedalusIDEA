# 13. INTEGRATIONS

| Integration | How | Status in v6 |
|---|---|---|
| Language servers (LSP) | `daedalus-ls` (bundled) first, then PATH/toolchain servers (`server_registry`); started via `lsp::tool_command` | shipped; **supervised** (timeouts, restarts, group kill) in progress |
| Debug adapters (DAP) | `gdb -i=dap`, `lldb-dap`, debugpy, … found by `dap::find_adapter_in` | shipped; supervised (no auto-restart) in progress |
| tree-sitter | grammars per edition (`grammar-*` features) | shipped; becomes the input of `daedalus-psi-parser` (in progress) |
| Git | `git2` (local ops) + system `git` (network) | shipped, unchanged |
| SQLite / MySQL | rusqlite (bundled) / `mysql` CLI | shipped, unchanged |
| Toolchains | official downloads into the edition vault, checksum-verified | shipped; one **toolchain probe** shared with HUB Doctor in progress |
| Daedalus HUB | separate app (`Collaboration/DaedalusHUB`), depends on `daedalus-core`/`-ui` by path; installs released IDEs; Doctor tab probes tools | shipped; Doctor uses the shared probe (HUB branch `v6/doctor`) in progress |
| Shared plugins | `../../AdditionalTools/DaedalusPlugins` (data-only packs) | shipped, unchanged |
| Updates | public feed `https://mrwizardtb.github.io/updates.json` via system `curl` | shipped, unchanged |
| Website | `web/site`: product pages, downloads, brand kit zip, architecture and roadmap JSON | v6 entries added as planned (local branch `v6-brand`) |
| Local model server | any server on a loopback address speaking the API `daedalus_ai::runtime` implements (list models, streamed chat) | in progress |
| Brand kit | `media/brand/kit` → `make-icons.py` / `make-brand.py` | in progress |

No integration sends data to a third-party service without a user action;
there is no analytics SDK.
