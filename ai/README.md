# Daedalus local AI layer

Daedalus has an optional AI assistant that works with **local models only**.
It is **off by default**, it is turned on by the user in
*Settings › AI Assistant (local)*, and it never contacts a cloud service.

## What is where

| Path | What |
|---|---|
| `platform/ai/daedalus-ai` | The runtime crate (no UI). |
| `platform/daedalus-services/src/ai_config.rs` | The `[ai]` section of `config.toml`. |
| `platform/daedalus-core/src/ai_state.rs` | `Command::Ai(AiAction)`, `AppState.ai`, effect `Command::AiRun`. |
| `platform/daedalus-app/src/ai_jobs.rs` | Runs requests on a thread. Cancel kills the curl process. |
| `platform/daedalus-ui/src/windows/tools/ai.rs` | The AI Assistant window and the Test connection button. |
| `ai/datasets-evals/` | Sample eval prompts and the `daedalus-ai-eval` how-to. |
| `ai/model-studio/` | Templates for building your own model and serving it locally. |

## Settings (`[ai]` in config.toml)

```toml
[ai]
enabled = false                       # explicit opt-in
backend = "ollama"                    # "ollama" | "llamacpp" | "openai-compatible-local"
endpoint = "http://127.0.0.1:11434"   # must be this computer
model = ""                            # empty: the first model the server lists
timeout_s = 120
max_context_chars = 12000
```

A bad value resets only that one setting. The loading is lenient, as for
every other section.

## Guarantees (each one has a test)

- **Off means off.** While `enabled = false`, the state layer emits no
  request and `runtime::Client::new` refuses. No process is started.
  Tests: `ai_state::tests::disabled_ai_asks_nothing` and
  `runtime::tests::disabled_ai_refuses_and_sends_nothing`.
- **Local only.** `endpoint::parse` accepts only `http(s)://` to
  `127.0.0.1`, `[::1]` or `localhost`. It rejects user info
  (`http://127.0.0.1@evil.com`), other spellings of an address (`127.1`,
  `2130706433`), percent escapes, backslashes, query strings and every other
  host. Requests are rebuilt from the checked parts, and the curl transport
  checks the final URL again.
- **No cloud models.** Some local servers can hand a request on to a cloud
  service. Ollama's `…-cloud` models, for example, run on ollama.com. A
  model named `*-cloud` or `*:cloud` is refused. Models that `/api/tags`
  marks as remote (`remote_host` / `remote_model`) are never offered or
  auto-picked (`runtime::tests::cloud_models_are_never_used`). An
  OpenAI-compatible server could still forward requests upstream on its
  own. That is the server's configuration and outside the IDE's control,
  so use one you run and trust.
- **curl is locked down.**
  - `-q` comes first, so `~/.curlrc` is ignored.
  - `--noproxy '*'` is set and the proxy variables are removed.
  - Redirects are not followed (`--max-redirs 0`).
  - `localhost` is pinned to 127.0.0.1 (`--resolve`).
  - The request body goes over stdin, never on the command line.
  - curl starts through `lsp::tool_command`, with no shell.
- **Only explicit actions ask.** Opening a project or a file sends nothing,
  even with AI on (`ai_state::tests::opening_a_project_and_files_asks_no_model`).
- **Bounded context** (`psi_context`). A question sends only parts of the
  active file:
  - the selection
  - the enclosing symbol
  - the imports
  - the outline

  These are cut to `max_context_chars`, lowest priority first. The assistant
  never sends the whole project or another file. A file outside the project
  root, or one that looks like a secret (`.env`, `*.pem`, `id_rsa`, …),
  contributes only an explicit selection. Paths are sent project-relative.
  The window shows what was sent. A checkbox turns editor context off; with
  it off, Ask sends only the question and Explain Selection sends only the
  selection.

## Using it

1. Run a local server. For example, install [Ollama](https://ollama.com) and
   run `ollama pull qwen2.5-coder:7b`. Or run llama.cpp's `llama-server -m model.gguf`.
2. Open *Settings › AI Assistant (local)*, tick *Use a local AI model*, pick
   the server kind and click **Test connection**.
3. Open *Tools › AI Assistant* (Ctrl+Alt+I). You can ask a question, use
   *Explain Selection*, or use *Explain Error* for the diagnostic on the
   caret line. *Insert* puts the first code block of the answer at the
   caret.

The AI assistant is not part of Daedalus Academy (the education edition).

## Not done yet

- `STUB(v6)`: `psi_context::LangSource` reads symbols from the tree-sitter
  outline (`daedalus-lang::outline`). Once the PSI crates (`lang/psi/*`)
  are merged, implement `ContextSource` on them instead.
- There are no inline completions or multi-file edits. Answers come back as
  text, and the user decides what goes into the code.
