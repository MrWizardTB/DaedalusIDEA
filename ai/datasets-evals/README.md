# AI eval sets

These are small prompt sets for checking a local model against simple
expectations. They are not benchmarks. They answer one question: does this
model, on this machine, give usable answers to everyday coding questions?

## Format (`*.jsonl`, one JSON object per line)

```json
{"id": "py-dict-get", "lang": "python", "prompt": "…", "checks": [{"contains": "get("}, {"regex": "(?i)8080"}]}
```

Each check is one of the following:

- `contains`: the text must appear (case-sensitive).
- `icontains`: the same, ignoring case.
- `not_contains`: the text must not appear.
- `regex`: a small pattern subset. It supports literals, `.`, `[a-z]`,
  `[^…]`, `\d \w \s` (and `\D \W \S`), `* + ?`, `^ $`, top-level `|` and a
  leading `(?i)`. There are no groups and no `{n}`. The approved
  dependencies have no regex crate, so the matcher is hand-written in
  `daedalus-ai/src/evals.rs`.

Lines that start with `//` are comments. An item passes when all its checks
pass.

`coding-basics.jsonl` has 16 original items covering Rust, Python,
JavaScript, Go, Java, C, SQL, git, HTML, regex and complexity. The checks
are deliberately loose: they catch answers that are wrong or off topic, but
they do not grade style.

## Running

From the repository root:

```sh
# Parse the datasets only (contacts nothing):
cargo run -p daedalus-ai --bin daedalus-ai-eval -- --check-only

# Against the model in Settings › AI (or override any of it):
cargo run -p daedalus-ai --bin daedalus-ai-eval -- --enable \
    --backend ollama --endpoint http://127.0.0.1:11434 --model qwen2.5-coder:7b
```

The tool prints one line per item and then a table with checks passed, time
in ms, and pass, FAIL or ERROR. It exits with 0 only when every item
passes.

The same rules apply as in the IDE:

- AI must be turned on, either in the settings or with `--enable`.
- Only a local endpoint is accepted.

## Adding items

- Write original prompts. Do not copy items from published benchmarks.
- Keep each prompt answerable in a few lines, and its checks robust to
  wording.
- Run `--check-only` after editing. The unit test `the_shipped_dataset_parses`
  checks every file too.
