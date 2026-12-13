# Regex in Python

The `re` module's main functions:

| Function | Returns |
|---|---|
| `re.search(p, s)` | the first match anywhere, or `None` |
| `re.match(p, s)` | a match only at the start, or `None` |
| `re.fullmatch(p, s)` | a match of the whole string, or `None` |
| `re.findall(p, s)` | a list of all matches (or their groups) |
| `re.finditer(p, s)` | an iterator of match objects |
| `re.sub(p, repl, s)` | the string with matches replaced |
| `re.split(p, s)` | the string split at the matches |

```python run
import re

s = "id: 42, id: 7"
print(re.search(r"\d+", s).group())
print(re.match(r"\d+", s))
print(re.fullmatch(r"id: \d+", "id: 42") is not None)
for m in re.finditer(r"\d+", s):
    print(m.group(), "at", m.span())
```

```output
42
None
True
42 at (4, 6)
7 at (12, 13)
```

Always check for `None` before using a match: `if m := re.search(...):`.

## sub with a function

The replacement can be a function that receives each match. That lets the replacement depend on what was found:

```python run
import re

def to_celsius(m: re.Match) -> str:
    f = float(m.group(1))
    return f"{(f - 32) * 5 / 9:.0f}°C"

print(re.sub(r"(\d+(?:\.\d+)?)°F", to_celsius, "Today 68°F, tomorrow 86°F."))
print(re.sub(r"\b[a-z]", lambda m: m.group().upper(), "the labyrinth of crete"))
print(re.subn(r"\s+", " ", "too    many   spaces"))
```

```output
Today 20°C, tomorrow 30°C.
The Labyrinth Of Crete
('too many spaces', 2)
```

## split

```python run
import re

print(re.split(r"[,;]\s*", "red, green;blue;  yellow"))
print(re.split(r"(\d+)", "a1b22c333"))          # a group keeps the separators
print(re.split(r"\s+", "  leading and trailing  ".strip()))
```

```output
['red', 'green', 'blue', 'yellow']
['a', '1', 'b', '22', 'c', '333', '']
['leading', 'and', 'trailing']
```

## Escaping user input

Text from users may contain regex characters. `re.escape` makes it literal:

```python run
import re

query = "C++ (2026)"
print(re.escape(query))
print(bool(re.search(re.escape(query), "Learn C++ (2026) today")))
```

```output
C\+\+\ \(2026\)
True
```

Without `re.escape`, `C++` would be a syntax error ("multiple repeat") and the brackets would create a group.

```quiz
? What does re.match do differently from re.search?
* It only matches at the start of the string
- It returns all matches
- It ignores case

? What can the replacement in re.sub be besides a string?
* A function that receives each match
- A list
- A regex

? Why call re.escape on user input?
* So special characters in it are matched literally
- To make matching faster
- To remove spaces
```
