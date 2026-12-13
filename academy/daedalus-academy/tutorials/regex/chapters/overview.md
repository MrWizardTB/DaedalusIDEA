# What Regular Expressions Are

A **regular expression** (regex) is a small pattern that describes a set of strings. With one line you can find every date in a log, check that an input looks like an email address, or rename thousands of files. Regexes work almost the same in Python, JavaScript, Java, Go, Rust, grep, sed, your IDE's search box and most databases.

```python run
import re

log = "Errors at 09:14 and 17:02, warning at 12:30."
print(re.findall(r"\d\d:\d\d", log))
```

```output
['09:14', '17:02', '12:30']
```

`\d` means "a digit", so `\d\d:\d\d` matches two digits, a colon and two digits.

![The regex engine walks the text, trying the pattern at each position](images/engine.svg)

## How matching works

The engine tries the pattern at the first position of the text; if it fails, it moves one character on and tries again. It reports the first place where the whole pattern matches (or, with `findall`, every non-overlapping match).

## Raw strings

In Python, write patterns as **raw strings**, `r"..."`, so backslashes reach the regex engine unchanged: `"\b"` is a backspace character, but `r"\b"` is the regex word boundary.

```python run
import re

print(len("\b"), len(r"\b"))
print(re.findall(r"\bcat\b", "cat catalog bobcat cat."))
```

```output
1 2
['cat', 'cat']
```

## Trying patterns

Every example in this tutorial is Python, but the patterns are what matter. Sites such as regex101.com explain a pattern piece by piece and are great for experimenting (choose the "Python" flavour).

```quiz
? What does the regex \d match?
* One digit
- The letter d
- Any number of digits

? Why use r"..." for patterns in Python?
* So backslashes are passed to the regex engine unchanged
- Raw strings are faster
- To make the pattern case-insensitive

? Where does the engine start looking for a match?
* At the first position, moving right until the pattern matches
- At the end of the text
- At a random position
```
