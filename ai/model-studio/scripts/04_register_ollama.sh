#!/usr/bin/env bash
# Step 4: write a Modelfile for the quantized GGUF and register it with the
# local Ollama as MODEL_NAME. Check the TEMPLATE in Modelfile.template
# matches your base model's chat format first (TODO there).
source "$(dirname "$0")/common.sh"
need MODEL_NAME "name for Ollama, e.g. daedalus-coder:local"
need_cmd ollama "https://ollama.com"
QUANT="${QUANT:-Q4_K_M}"
GGUF="$WORK_DIR/model-$QUANT.gguf"
[[ -f "$GGUF" ]] || { echo "No $GGUF: run step 3 first." >&2; exit 2; }
MODELFILE="$WORK_DIR/Modelfile"
sed -e "s|{{GGUF_PATH}}|$GGUF|" -e "s|{{NUM_CTX}}|${NUM_CTX:-8192}|" \
    "$STUDIO_DIR/Modelfile.template" > "$MODELFILE"
ollama create "$MODEL_NAME" -f "$MODELFILE"
ollama show "$MODEL_NAME" >/dev/null && echo "Registered $MODEL_NAME. Select it in Settings › AI Assistant (local)."
