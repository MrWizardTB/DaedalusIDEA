# Basic Syntax

Syntax is the set of rules for how a program is written. Python's rules are short, and most of them exist to keep code readable.

## Statements and lines

Normally each statement sits on its own line. Python runs them from top to bottom.

```python run
print("first")
print("second")
print("third")
```

```output
first
second
third
```

You *can* put two statements on one line with a semicolon, but it is considered poor style:

```python
x = 1; y = 2
```

## Indentation defines blocks

Many statements, like `if`, `for` and `def`, end with a colon `:` and are followed by an indented *block*. Every line of the block must be indented by the same amount; four spaces is the standard.

```python run
temperature = 25

if temperature > 20:
    print("It is warm.")
    print("Wear a T-shirt.")
print("This line always runs.")
```

```output
It is warm.
Wear a T-shirt.
This line always runs.
```

If the indentation is inconsistent, Python stops with an `IndentationError` before running anything.

## Case sensitivity

Python is case-sensitive: `name`, `Name` and `NAME` are three different names.

```python run
name = "lower"
Name = "Capital"
print(name, Name)
```

```output
lower Capital
```

## Long lines

A statement can continue onto the next line while brackets are open. This is the clean way to split a long expression:

```python run
total = (1 + 2 + 3
         + 4 + 5 + 6)
print(total)
```

```output
21
```

## Identifiers and keywords

Names for variables, functions and classes are called *identifiers*. They may contain letters, digits and underscores, and must not start with a digit. A few words are reserved *keywords* and cannot be used as names:

| Keywords | | | | |
|---|---|---|---|---|
| `False` | `None` | `True` | `and` | `as` |
| `def` | `del` | `elif` | `else` | `for` |
| `if` | `import` | `in` | `is` | `return` |
| `class` | `while` | `with` | `try` | `lambda` |

The full list is printed by the `keyword` module:

```python run
import keyword

print(len(keyword.kwlist) > 30)
print("for" in keyword.kwlist)
```

```output
True
True
```

## Docstrings

A string on the first line of a function, class or file is a *docstring*: documentation that tools and `help()` can read.

```python run
def greet():
    """Print a friendly greeting."""
    print("Hello!")

greet()
print(greet.__doc__)
```

```output
Hello!
Print a friendly greeting.
```

```quiz
? What starts an indented block in Python?
- A semicolon at the end of the line
* A colon at the end of the line
- A curly brace

? Are `total` and `Total` the same variable?
- Yes, Python ignores case
* No, Python is case-sensitive

? Which of these is a valid identifier?
- 2nd_place
- class
* second_place
> Identifiers cannot start with a digit, and `class` is a keyword.
```
