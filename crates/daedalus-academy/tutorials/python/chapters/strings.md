# Strings

A string (`str`) is a sequence of characters. You can write one with single quotes, double quotes, or triple quotes for text that spans several lines.

```python run
a = 'single'
b = "double"
c = """three
lines
here"""
print(a, b)
print(c)
```

```output
single double
three
lines
here
```

## Escape characters

A backslash starts an *escape sequence* inside a string:

| Escape | Means |
|---|---|
| `\n` | New line |
| `\t` | Tab |
| `\\` | A backslash |
| `\"` | A double quote |

```python run
print("Name:\tAda\nRole:\t\"engineer\"")
print(r"C:\new\table")
```

```output
Name:	Ada
Role:	"engineer"
C:\new\table
```

The `r` prefix makes a *raw string*, where backslashes are kept as they are.

## Indexing and slicing

Each character has a position, starting at 0. Negative positions count from the end. A *slice* `s[start:stop]` takes the characters from `start` up to, but not including, `stop`.

```python run
word = "Python"
print(word[0], word[5], word[-1])
print(word[0:2], word[2:], word[:4])
print(word[::-1])
print(len(word))
```

```output
P n n
Py thon Pyth
nohtyP
6
```

Strings are *immutable*: you cannot change a character in place. Methods return new strings instead.

## Common methods

```python run
s = "  Hello, World  "
print(s.strip())
print(s.strip().lower())
print(s.strip().upper())
print(s.strip().replace("World", "Python"))
print("a,b,c".split(","))
print("-".join(["2026", "12", "07"]))
print("hello".startswith("he"), "hello".find("l"))
```

```output
Hello, World
hello, world
HELLO, WORLD
Hello, Python
['a', 'b', 'c']
2026-12-07
True 2
```

## Combining strings

Use `+` to join strings and `*` to repeat them. To put values *inside* a string, f-strings are the clearest way: put an `f` before the quote and expressions in braces.

```python run
name = "Ada"
year = 1815
print("Hello, " + name + "!")
print("=" * 10)
print(f"{name} was born in {year}, {2026 - year} years ago.")
print(f"{3.14159:.2f} | {42:>5} | {7:03d}")
```

```output
Hello, Ada!
==========
Ada was born in 1815, 211 years ago.
3.14 |    42 | 007
```

The part after `:` is a *format spec*: `.2f` means two decimals, `>5` right-aligns in five characters, `03d` pads with zeros.

## Membership

`in` checks whether one string contains another:

```python run
print("py" in "happy")
print("Py" in "happy")
```

```output
True
False
```

```quiz
? What is `"banana"[1:4]`?
- "ban"
* "ana"
- "anan"
> The slice takes positions 1, 2 and 3.

? What does `"a-b".split("-")` return?
* ['a', 'b']
- "a b"
- ('a', 'b')

? Which line prints `Total: 5`?
- print("Total: {2 + 3}")
* print(f"Total: {2 + 3}")
- print("Total: " + 5)
> Without the `f` prefix the braces are printed literally, and `"..." + 5` is a type error.
```
