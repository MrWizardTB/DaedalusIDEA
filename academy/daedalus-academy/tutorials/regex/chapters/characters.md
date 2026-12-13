# Literals and Character Classes

Most characters match themselves: the pattern `cat` matches the text "cat". The special characters, which must be escaped with `\` to match literally, are:

```text
.  ^  $  *  +  ?  {  }  [  ]  \  |  (  )
```

```python run
import re

print(re.findall(r"3.14", "3.14 and 3x14"))      # . matches any character
print(re.findall(r"3\.14", "3.14 and 3x14"))     # \. matches only a dot
print(re.findall(r"\$\d+", "Price: $40, was $55"))
```

```output
['3.14', '3x14']
['3.14']
['$40', '$55']
```

## Character classes

Square brackets match **one** character from a set:

| Pattern | Matches one… |
|---|---|
| `[aeiou]` | vowel |
| `[a-z]` | lowercase letter (a range) |
| `[A-Za-z0-9_]` | letter, digit or underscore |
| `[^0-9]` | character that is **not** a digit (`^` first means "not") |

```python run
import re

text = "Grey or gray? Both colours."
print(re.findall(r"gr[ae]y", text, re.IGNORECASE))
print(re.findall(r"[aeiou]", "regex"))
print("".join(re.findall(r"[^aeiou ]", "hello world")))
```

```output
['Grey', 'gray']
['e', 'e']
hllwrld
```

## Shorthand classes

| Shorthand | Means | Opposite |
|---|---|---|
| `\d` | digit `[0-9]` | `\D` not a digit |
| `\w` | word character `[A-Za-z0-9_]` (and other letters) | `\W` |
| `\s` | whitespace: space, tab, newline | `\S` |
| `.` | any character except newline | |

```python run
import re

s = "Order #A-1023 shipped on 2026-12-13 to Zoë"
print(re.findall(r"\d+", s))
print(re.findall(r"\w+", s))
print(re.findall(r"\S+", "  tabs\tand   spaces  "))
```

```output
['1023', '2026', '12', '13']
['Order', 'A', '1023', 'shipped', 'on', '2026', '12', '13', 'to', 'Zoë']
['tabs', 'and', 'spaces']
```

In Python 3, `\w` and `\d` understand Unicode, which is why `Zoë` is one word.

![A character class matches exactly one character from its set](images/classes.svg)

```quiz
? What does [^0-9] match?
* One character that is not a digit
- A digit at the start of the text
- Zero or more digits

? How do you match a literal dot?
- .
* \.
- [.]+

? Which shorthand matches a space or a tab?
- \w
- \d
* \s
```
