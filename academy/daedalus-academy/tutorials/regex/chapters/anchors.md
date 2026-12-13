# Anchors and Word Boundaries

Anchors match a **position**, not a character.

| Anchor | Position |
|---|---|
| `^` | start of the text (or of each line with `re.MULTILINE`) |
| `$` | end of the text (or of each line) |
| `\b` | a word boundary: between a word character and a non-word character |
| `\B` | not a word boundary |
| `\A`, `\Z` | start and end of the text, always |

```python run
import re

print(bool(re.search(r"^Hello", "Hello world")))
print(bool(re.search(r"^Hello", "Say Hello")))
print(bool(re.search(r"world$", "Hello world")))
print(bool(re.search(r"^\d+$", "12345")), bool(re.search(r"^\d+$", "123a5")))
```

```output
True
False
True
True False
```

`^...$` around a pattern means "the whole text must match"; Python's `re.fullmatch` does the same.

## Word boundaries

```python run
import re

text = "The cat sat on the category of concatenation."
print(re.findall(r"cat", text))
print(re.findall(r"\bcat\b", text))
print(re.findall(r"\bcat\w*", text))
print(re.sub(r"\bthe\b", "THE", text, flags=re.IGNORECASE))
```

```output
['cat', 'cat', 'cat']
['cat']
['cat', 'category']
THE cat sat on THE category of concatenation.
```

![\b sits between a word character and a non-word character](images/boundary.svg)

## Lines

```python run
import re

log = """INFO start
ERROR disk full
INFO retry
ERROR network down"""

print(re.findall(r"^ERROR .*$", log))                 # no match: ^ is the start of the whole text
print(re.findall(r"^ERROR .*$", log, re.MULTILINE))   # each line
```

```output
[]
['ERROR disk full', 'ERROR network down']
```

```quiz
? What does ^\d+$ require?
* The whole text consists of digits
- The text starts with a digit
- The text contains a digit

? Which pattern matches "cat" but not inside "category"?
* \bcat\b
- ^cat
- cat+

? What does re.MULTILINE change?
* ^ and $ match at the start and end of every line
- . also matches newlines
- Matching ignores case
```
