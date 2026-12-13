# Quantifiers

A quantifier says how many times the item before it may repeat:

| Quantifier | Means |
|---|---|
| `*` | 0 or more |
| `+` | 1 or more |
| `?` | 0 or 1 (optional) |
| `{3}` | exactly 3 |
| `{2,4}` | 2 to 4 |
| `{2,}` | 2 or more |

```python run
import re

print(re.findall(r"colou?r", "color colour colouur"))
print(re.findall(r"\d{3}-\d{4}", "Call 555-1234 or 55-12345"))
print(re.findall(r"ha+", "h ha haaa"))
print(re.findall(r"ab*", "a ab abbb b"))
```

```output
['color', 'colour']
['555-1234']
['ha', 'haaa']
['a', 'ab', 'abbb']
```

## Greedy and lazy

Quantifiers are **greedy**: they take as much as they can, then give back only what is needed. Adding `?` makes them **lazy**: they take as little as possible.

```python run
import re

html = "<b>bold</b> and <i>italic</i>"
print(re.findall(r"<.+>", html))     # greedy: one long match
print(re.findall(r"<.+?>", html))    # lazy: each tag
print(re.findall(r"<[^>]+>", html))  # often better: "anything but >"
```

```output
['<b>bold</b> and <i>italic</i>']
['<b>', '</b>', '<i>', '</i>']
['<b>', '</b>', '<i>', '</i>']
```

![Greedy .+ runs to the last >; lazy .+? stops at the first](images/greedy.svg)

A negated class like `[^>]+` is usually clearer and faster than a lazy `.+?`, because it can never run past the end of the tag.

## Quantifying a group

A quantifier applies to the single item before it. To repeat several characters, group them with parentheses:

```python run
import re

print(re.fullmatch(r"(ab)+", "ababab") is not None)
print(re.fullmatch(r"ab+", "ababab") is not None)
print(re.findall(r"(?:\d{1,3}\.){3}\d{1,3}", "hosts 10.0.0.1 and 192.168.1.20"))
```

```output
True
False
['10.0.0.1', '192.168.1.20']
```

`(?:...)` is a group that does not capture (the next chapter explains captures).

```quiz
? What does colou?r match?
* color and colour
- Only colour
- colouur

? What is the difference between .+ and .+? ?
* .+ takes as much as possible; .+? as little as possible
- .+? is optional
- There is none

? How do you repeat the two characters "ab" one or more times?
- ab+
* (ab)+
- [ab]+
```
