# Where to Go Next

Congratulations, you have covered the core of Python! You can now write programs with variables, conditions, loops, functions, data structures, files, exceptions and classes. Here is a small program that uses most of it:

```python run
from dataclasses import dataclass
from collections import Counter

@dataclass
class Order:
    customer: str
    item: str
    price: float

orders = [
    Order("ada", "tea", 2.5),
    Order("alan", "cake", 4.0),
    Order("ada", "cake", 4.0),
    Order("grace", "tea", 2.5),
]

totals = {}
for o in orders:
    totals[o.customer] = totals.get(o.customer, 0) + o.price

best = max(totals, key=totals.get)
popular = Counter(o.item for o in orders).most_common(1)[0][0]

print(f"Revenue: {sum(totals.values()):.2f}")
print(f"Best customer: {best} ({totals[best]:.2f})")
print(f"Most popular item: {popular}")
```

```output
Revenue: 13.00
Best customer: ada (6.50)
Most popular item: tea
```

## Practice ideas

- **A number guessing game** with `random` and `input()`.
- **A to-do list** that saves to a JSON file between runs.
- **A word counter** that reads a text file and prints the 10 most common words.
- **A unit converter** with a function per conversion and tests for each.

## Testing your code

Python includes `unittest`, and assertions are the simplest check of all:

```python run
def slugify(title):
    return "-".join(title.lower().split())

assert slugify("Hello World") == "hello-world"
assert slugify("  Many   spaces ") == "many-spaces"
print("all checks passed")
```

```output
all checks passed
```

## Topics to explore

| Topic | Look up |
|---|---|
| Type hints | `typing`, checked by tools like mypy |
| Virtual environments | `python3 -m venv` |
| Web development | Flask, Django, FastAPI |
| Data analysis | pandas, NumPy, matplotlib |
| Automation | `pathlib`, `subprocess`, `shutil` |
| Concurrency | `threading`, `asyncio` |

> Read other people's code, and write a lot of your own. In the library you will also find tutorials for Rust, Go, Java, C, SQL and the web, which make good second languages.

```quiz
? Which tool runs the built-in test framework?
* unittest
- pytester
- checkit

? What does `assert condition` do when the condition is false?
- Prints a warning and continues
* Raises an AssertionError
- Nothing
```
