# Working with Files

Programs often read data from files and save results to them. Python's built-in `open()` function does both.

## Writing a file

```python run
with open("notes.txt", "w", encoding="utf-8") as f:
    f.write("first line\n")
    f.write("second line\n")

print("saved")
```

```output
saved
```

The `with` statement closes the file automatically when the block ends, even if an error happens. Always use it.

## File modes

| Mode | Meaning |
|---|---|
| `"r"` | Read (the default); the file must exist |
| `"w"` | Write; creates the file or **empties** an existing one |
| `"a"` | Append to the end; creates the file if needed |
| `"x"` | Create; fails if the file exists |
| `"b"` | Binary, added to the others: `"rb"`, `"wb"` |

## Reading a file

```python run
with open("notes.txt", "w", encoding="utf-8") as f:
    f.write("apple\nbanana\ncherry\n")

with open("notes.txt", encoding="utf-8") as f:
    content = f.read()
print(repr(content))

with open("notes.txt", encoding="utf-8") as f:
    for number, line in enumerate(f, start=1):
        print(number, line.strip())
```

```output
'apple\nbanana\ncherry\n'
1 apple
2 banana
3 cherry
```

Looping over the file reads one line at a time, so it works even for files larger than memory. `line.strip()` removes the newline at the end.

## Appending

```python run
with open("log.txt", "w", encoding="utf-8") as f:
    f.write("start\n")
for event in ["login", "logout"]:
    with open("log.txt", "a", encoding="utf-8") as f:
        f.write(event + "\n")

with open("log.txt", encoding="utf-8") as f:
    print(f.read().split())
```

```output
['start', 'login', 'logout']
```

## pathlib

The `pathlib` module treats paths as objects and has handy shortcuts:

```python run
from pathlib import Path

p = Path("data") / "report.txt"
p.parent.mkdir(exist_ok=True)
p.write_text("total: 42\n", encoding="utf-8")

print(p.name, p.suffix, p.exists())
print(p.read_text(encoding="utf-8").strip())
```

```output
report.txt .txt True
total: 42
```

## CSV and JSON

```python run
import csv
import json

with open("people.csv", "w", newline="", encoding="utf-8") as f:
    writer = csv.writer(f)
    writer.writerow(["name", "born"])
    writer.writerow(["Ada", 1815])
    writer.writerow(["Alan", 1912])

with open("people.csv", newline="", encoding="utf-8") as f:
    rows = list(csv.DictReader(f))
print(rows[1]["name"], rows[1]["born"])

with open("people.json", "w", encoding="utf-8") as f:
    json.dump(rows, f)
with open("people.json", encoding="utf-8") as f:
    print(len(json.load(f)), "records")
```

```output
Alan 1912
2 records
```

## Handling missing files

```python run
try:
    with open("does-not-exist.txt", encoding="utf-8") as f:
        print(f.read())
except FileNotFoundError:
    print("No such file, using defaults")
```

```output
No such file, using defaults
```

```quiz
? What happens when you open an existing file with mode `"w"`?
- New text is added at the end
* Its content is erased first
- An error is raised

? Why use `with open(...) as f:`?
* The file is closed automatically when the block ends
- It makes reading faster
- It is the only way to open a file

? Which mode adds text to the end of a file?
- "w"
- "r"
* "a"
```
