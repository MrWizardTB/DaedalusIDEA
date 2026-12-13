# Flags and Verbose Patterns

Flags change how the whole pattern behaves.

| Flag | Inline | Effect |
|---|---|---|
| `re.IGNORECASE` | `(?i)` | upper and lower case are the same |
| `re.MULTILINE` | `(?m)` | `^` and `$` match at every line |
| `re.DOTALL` | `(?s)` | `.` also matches newline |
| `re.VERBOSE` | `(?x)` | whitespace and `#` comments in the pattern are ignored |
| `re.ASCII` | `(?a)` | `\w`, `\d`, `\s` match ASCII only |

```python run
import re

text = "Start\nmiddle\nEND"
print(re.findall(r"start.*end", text, re.IGNORECASE))
print(re.findall(r"start.*end", text, re.IGNORECASE | re.DOTALL))
print(re.findall(r"(?i)^[a-z]+$", text, re.MULTILINE))
print(re.findall(r"\w+", "naïve café", re.ASCII))
```

```output
[]
['Start\nmiddle\nEND']
['Start', 'middle', 'END']
['na', 've', 'caf']
```

Combine flags with `|`, or put them inline at the start of the pattern.

## Verbose patterns

Long patterns become unreadable fast. `re.VERBOSE` lets you spread a pattern over lines and comment it:

```python run
import re

phone = re.compile(r"""
    ^
    (?:\+(?P<country>\d{1,3})[ -]?)?   # optional country code
    \(?(?P<area>\d{3})\)?              # area code, maybe in brackets
    [ -.]?
    (?P<number>\d{3}[ -.]?\d{4})       # the local number
    $
""", re.VERBOSE)

for s in ["+1 (555) 123-4567", "555.123.4567", "5551234567", "12-34"]:
    m = phone.match(s)
    print(f"{s:20}", m.groupdict() if m else "no match")
```

```output
+1 (555) 123-4567    {'country': '1', 'area': '555', 'number': '123-4567'}
555.123.4567         {'country': None, 'area': '555', 'number': '123.4567'}
5551234567           {'country': None, 'area': '555', 'number': '1234567'}
12-34                no match
```

In verbose mode, write a literal space as `[ ]` or `\ `, since plain spaces are ignored.

## Compiling patterns

`re.compile` turns a pattern into an object you can reuse. Python caches recent patterns anyway, so the main benefit is readability: a named, documented pattern defined once.

```python run
import re

WORD = re.compile(r"[a-z']+", re.IGNORECASE)
counts = {}
for w in WORD.findall("It's a maze. A maze, it's said, is a puzzle."):
    counts[w.lower()] = counts.get(w.lower(), 0) + 1
print(sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))[:3])
```

```output
[('a', 3), ("it's", 2), ('maze', 2)]
```

```quiz
? Which flag makes . match a newline?
- re.MULTILINE
* re.DOTALL
- re.VERBOSE

? What is (?i) at the start of a pattern?
* The inline form of IGNORECASE
- A lookahead
- A group named i

? In a VERBOSE pattern, how do you match a literal space?
* [ ] or \ (backslash space)
- A plain space
- \s only
```
