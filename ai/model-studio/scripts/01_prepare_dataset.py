#!/usr/bin/env python3
"""Turn instruction examples into chat-format JSONL with a train/valid split.

Input (one object per line): {"instruction": ..., "input": optional, "output": ...}
Output: <out_dir>/train.jsonl and <out_dir>/valid.jsonl, each line
{"messages": [{"role": "system", ...}, {"role": "user", ...}, {"role": "assistant", ...}]}

This step is real and runs as is; what goes into raw.jsonl is up to you.
"""
import json
import random
import sys
from pathlib import Path

SYSTEM = "You are a concise coding assistant inside the Daedalus IDE."


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: 01_prepare_dataset.py RAW.jsonl OUT_DIR", file=sys.stderr)
        return 2
    raw, out = Path(sys.argv[1]), Path(sys.argv[2])
    rows = []
    for n, line in enumerate(raw.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip():
            continue
        ex = json.loads(line)
        if not ex.get("instruction") or not ex.get("output"):
            print(f"line {n}: needs instruction and output", file=sys.stderr)
            return 1
        user = ex["instruction"] + (f"\n\n```\n{ex['input']}\n```" if ex.get("input") else "")
        rows.append({"messages": [
            {"role": "system", "content": SYSTEM},
            {"role": "user", "content": user},
            {"role": "assistant", "content": ex["output"]},
        ]})
    if len(rows) < 20:
        print(f"only {len(rows)} examples: too few to fine-tune meaningfully", file=sys.stderr)
    random.Random(42).shuffle(rows)
    cut = max(1, len(rows) // 10)
    out.mkdir(parents=True, exist_ok=True)
    for name, part in (("valid.jsonl", rows[:cut]), ("train.jsonl", rows[cut:])):
        with open(out / name, "w", encoding="utf-8") as f:
            for r in part:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        print(f"{out / name}: {len(part)} examples")
    return 0


if __name__ == "__main__":
    sys.exit(main())
