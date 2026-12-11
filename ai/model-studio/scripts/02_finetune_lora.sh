#!/usr/bin/env bash
# Step 2: LoRA fine-tune of BASE_MODEL on data/train.jsonl, then merge.
#
# TEMPLATE. It outlines a transformers + peft + trl run; nothing was trained
# for this repository. Fill in the TODOs, check the hyperparameters for your
# GPU, and read the trainer's docs before running. Unsloth or Axolotl are
# good alternatives: replace the Python block with their command.
source "$(dirname "$0")/common.sh"
need BASE_MODEL "Hugging Face id or local path of the base model"
need_cmd python3 "Python 3.10+ with torch, transformers, peft, trl, datasets"
DATA_DIR="${DATA_DIR:-$STUDIO_DIR/data}"
[[ -f "$DATA_DIR/train.jsonl" ]] || { echo "Run 01_prepare_dataset.py first ($DATA_DIR/train.jsonl)." >&2; exit 2; }

echo "TODO: review the LoRA settings in $0 (rank, alpha, epochs, batch size, max length)."
echo "Remove the next line once you have."
exit 3

BASE_MODEL="$BASE_MODEL" DATA_DIR="$DATA_DIR" WORK_DIR="$WORK_DIR" python3 - <<'PY'
import os
from datasets import load_dataset
from peft import LoraConfig
from transformers import AutoModelForCausalLM, AutoTokenizer
from trl import SFTConfig, SFTTrainer

base, data, work = os.environ["BASE_MODEL"], os.environ["DATA_DIR"], os.environ["WORK_DIR"]
tok = AutoTokenizer.from_pretrained(base)
model = AutoModelForCausalLM.from_pretrained(base, torch_dtype="auto", device_map="auto")
ds = load_dataset("json", data_files={"train": f"{data}/train.jsonl", "validation": f"{data}/valid.jsonl"})
lora = LoraConfig(
    r=16, lora_alpha=32, lora_dropout=0.05, task_type="CAUSAL_LM",
    target_modules="all-linear",  # TODO: narrow to the attention projections if memory is tight
)
args = SFTConfig(
    output_dir=f"{work}/adapter",
    num_train_epochs=2,               # TODO
    per_device_train_batch_size=2,    # TODO
    gradient_accumulation_steps=8,    # TODO
    learning_rate=2e-4,               # TODO
    max_length=2048,                  # TODO: your data's length
    logging_steps=10,
    eval_strategy="epoch",
    save_strategy="epoch",
    bf16=True,                        # TODO: False on GPUs without bf16
)
trainer = SFTTrainer(model=model, args=args, train_dataset=ds["train"],
                     eval_dataset=ds["validation"], processing_class=tok, peft_config=lora)
trainer.train()
trainer.save_model(f"{work}/adapter")
merged = trainer.model.merge_and_unload()
merged.save_pretrained(f"{work}/merged", safe_serialization=True)
tok.save_pretrained(f"{work}/merged")
print(f"merged model in {work}/merged")
PY
