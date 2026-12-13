# Alternation and Backreferences

## Alternation

`|` means "or". It has the lowest priority of all regex operators, so it splits the whole pattern unless you put it in a group:

```python run
import re

print(re.findall(r"cat|dog", "cats and dogs"))
print(re.findall(r"\b(?:jpg|jpeg|png)\b", "a.jpg b.png c.gif d.jpeg"))
print(bool(re.search(r"^yes|no$", "yes, I said no")))       # True: surprise!
print(bool(re.search(r"^(?:yes|no)$", "yes, I said no")))   # False: what was meant
```

```output
['cat', 'dog']
['jpg', 'png', 'jpeg']
True
False
```

`^yes|no$` means "`^yes` OR `no$`", not "yes or no for the whole text". Group the alternatives: `^(?:yes|no)$`.

The engine tries alternatives **left to right** and takes the first that works, so put longer alternatives first when one is a prefix of another:

```python run
import re

print(re.findall(r"\b(?:Java|JavaScript)\b", "JavaScript and Java"))
print(re.findall(r"Java|JavaScript", "JavaScript and Java"))
print(re.findall(r"JavaScript|Java", "JavaScript and Java"))
```

```output
['JavaScript', 'Java']
['Java', 'Java']
['JavaScript', 'Java']
```

## Backreferences

`\1` matches **the same text** that group 1 matched earlier. It finds repeats:

```python run
import re

print(re.findall(r"\b(\w+) \1\b", "this is is a test test of the the code"))
print(re.sub(r"\b(\w+) \1\b", r"\1", "this is is a test test"))
print(bool(re.fullmatch(r"(['\"]).*\1", "'quoted'")), bool(re.fullmatch(r"(['\"]).*\1", "'mixed\"")))
```

```output
['is', 'test', 'the']
this is a test
True False
```

![\1 must repeat exactly what group 1 captured](images/backref.svg)

## Backreferences in replacements

In `re.sub`, `\1` (or `\g<name>`) in the replacement inserts a captured group, so you can reorder text:

```python run
import re

dates = "Due 2026-12-13, paid 2026-12-20."
print(re.sub(r"(\d{4})-(\d{2})-(\d{2})", r"\3/\2/\1", dates))
print(re.sub(r"(?P<first>\w+) (?P<last>\w+)", r"\g<last>, \g<first>", "Ada Lovelace"))
```

```output
Due 13/12/2026, paid 20/12/2026.
Lovelace, Ada
```

```quiz
? What does ^yes|no$ actually mean?
* ^yes OR no$
- The whole text is yes or no
- yes followed by no

? What does \1 match?
* The exact text captured by group 1
- Any single character
- The digit 1

? How do you swap two captured words in re.sub?
* Use \2 \1 in the replacement
- Use $2 $1 in the pattern
- It is not possible with regex
```
