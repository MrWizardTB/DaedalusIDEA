# Model studio: build and serve your own local model

This folder holds the recipe for making your own coding model and serving it
to Daedalus on your own computer. The steps are:

1. Fine-tune a small open model with LoRA.
2. Convert it to GGUF and quantize it.
3. Register it with Ollama (or serve it with llama.cpp).
4. Select it in *Settings › AI Assistant (local)*.

**These are templates, not a working pipeline.** No model was trained for
this repository and no results are claimed. Every script stops at its
`TODO` markers until you fill them in: the base model, the data, and the
hyperparameters. Read each script before you run it. Training downloads
base weights and Python packages, and it needs a GPU or a lot of patience.
Daedalus itself never runs these scripts.

## Requirements (your choice of tools)

| Step | Tools |
|---|---|
| Data prep | Python 3.10+ |
| LoRA fine-tune | PyTorch, `transformers`, `peft`, `datasets`, `trl` (or Unsloth / Axolotl) |
| Convert / quantize | A llama.cpp checkout: `convert_hf_to_gguf.py`, `llama-quantize` |
| Serve | [Ollama](https://ollama.com) or llama.cpp `llama-server` |

Check the licence of the base model and of all your training data. The
model you publish inherits both.

## Steps

```sh
cd ai/model-studio
# 0. Settings for every step
cp studio.env.example studio.env    # then edit it

# 1. Your examples → chat-format JSONL (train/valid split)
python3 scripts/01_prepare_dataset.py data/raw.jsonl data/

# 2. LoRA fine-tune (writes an adapter, then a merged model)
scripts/02_finetune_lora.sh

# 3. GGUF + quantize with llama.cpp
scripts/03_convert_gguf.sh

# 4. Register with Ollama (writes a Modelfile and runs `ollama create`)
scripts/04_register_ollama.sh

# 5. Score it on the eval set
cargo run -p daedalus-ai --bin daedalus-ai-eval -- --enable --model "$MODEL_NAME"
```

Then open *Settings › AI Assistant (local)*, set Model to your
`MODEL_NAME`, and click **Test connection**.

## Data format for step 1

The input is one JSON object per line:

```json
{"instruction": "Explain this Rust error …", "input": "optional code", "output": "the answer you want"}
```

Write or collect examples that you have the rights to use. A few hundred
good examples beat many poor ones. Keep the eval prompts out of the
training data, or the eval scores mean nothing.

## Serving without Ollama

With a llama.cpp server:

```sh
llama-server -m out/model-Q4_K_M.gguf --host 127.0.0.1 --port 8080
```

Then set *Server kind* to *llama.cpp server* and the address to
`http://127.0.0.1:8080`. Keep `--host 127.0.0.1`. Daedalus only talks to
this computer, and the server should not be reachable from your network
either.
