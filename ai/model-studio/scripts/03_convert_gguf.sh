#!/usr/bin/env bash
# Step 3: merged Hugging Face model → GGUF (f16) → quantized GGUF, with
# llama.cpp's own tools. Needs a llama.cpp checkout with built binaries.
source "$(dirname "$0")/common.sh"
need LLAMA_CPP_DIR "path to a llama.cpp checkout (built)"
QUANT="${QUANT:-Q4_K_M}"
MERGED="$WORK_DIR/merged"
[[ -d "$MERGED" ]] || { echo "No merged model at $MERGED: run step 2 first." >&2; exit 2; }
CONVERT="$LLAMA_CPP_DIR/convert_hf_to_gguf.py"
QUANTIZE=""
for q in "$LLAMA_CPP_DIR/build/bin/llama-quantize" "$LLAMA_CPP_DIR/llama-quantize"; do
    [[ -x "$q" ]] && QUANTIZE="$q" && break
done
[[ -f "$CONVERT" ]] || { echo "Missing $CONVERT" >&2; exit 2; }
[[ -n "$QUANTIZE" ]] || { echo "Build llama.cpp first (llama-quantize not found)." >&2; exit 2; }

F16="$WORK_DIR/model-f16.gguf"
OUT="$WORK_DIR/model-$QUANT.gguf"
python3 "$CONVERT" "$MERGED" --outfile "$F16" --outtype f16
"$QUANTIZE" "$F16" "$OUT" "$QUANT"
echo "GGUF: $OUT"
echo "Optional: check it with  $LLAMA_CPP_DIR/build/bin/llama-cli -m $OUT -p 'fn main() {'"
