# Modules and Packages

As programs grow, you split them into several files. Each `.py` file is a *module*, and a folder of modules is a *package*. Python also ships with a large *standard library* of ready-made modules.

## Importing

```python run
import math
from datetime import date
from random import choice as pick

print(math.sqrt(16))
print(date(2026, 12, 25).strftime("%A"))
print(pick(["only one choice"]))
```

```output
4.0
Friday
only one choice
```

- `import math` makes the module available as `math`.
- `from datetime import date` brings in one name directly.
- `as` gives an imported name a different, shorter name.

Avoid `from module import *`: it fills your file with names you cannot see, and makes code hard to follow.

## A tour of the standard library

| Module | For |
|---|---|
| `math`, `statistics`, `random` | Numbers |
| `datetime`, `time` | Dates and times |
| `os`, `pathlib`, `shutil` | Files and folders |
| `json`, `csv` | Data formats |
| `re` | Regular expressions |
| `collections`, `itertools` | Extra data structures and iteration tools |
| `unittest` | Testing |

```python run
import statistics
import json

data = [4, 8, 15, 16, 23, 42]
print(statistics.mean(data), statistics.median(data))
print(json.dumps({"lang": "Python", "fun": True}))
print(json.loads('[1, 2, {"a": null}]'))
```

```output
18 15.5
{"lang": "Python", "fun": true}
[1, 2, {'a': None}]
```

## Writing your own module

Any file is a module. With these two files side by side:

```python
# geometry.py
PI = 3.14159

def circle_area(r):
    return PI * r * r
```

```python
# main.py
import geometry

print(geometry.circle_area(2))
```

Running `main.py` prints `12.56636`.

## if __name__ == "__main__"

When a file is run directly, Python sets its `__name__` to `"__main__"`; when it is imported, `__name__` is the module's name. This lets a file be both a program and a library:

```python run
def main():
    print("Running as a program")

if __name__ == "__main__":
    main()
```

```output
Running as a program
```

## Packages and pip

A package is a folder containing modules (and usually an `__init__.py` file). Thousands of third-party packages are published on PyPI and installed with `pip`:

```bash
python3 -m pip install requests
```

It is good practice to install packages into a *virtual environment* per project:

```bash
python3 -m venv .venv
source .venv/bin/activate
```

```quiz
? Which statement imports only the `sqrt` function from `math`?
- import sqrt from math
* from math import sqrt
- import math.sqrt as only

? What is `__name__` inside a file that is run directly?
- The file name
* "__main__"
- None

? What tool installs third-party packages?
- pyinstall
* pip
- import
```
