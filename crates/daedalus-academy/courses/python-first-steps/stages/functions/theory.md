# Functions and decisions

`def` names a piece of work you can reuse. Its result comes back with
`return`; a function without one returns `None`.

```python
def area(width, height):
    return width * height
```

## Decisions

`if`, `elif` and `else` pick a path. Returning early keeps each case short:

```python
def sign(n):
    if n < 0:
        return "negative"
    return "zero or positive"
```

Python reads indentation as structure: the body of a function or an
`if` is the indented block below it.

**Your task:** fill in `temperature.py`, then press **Check**. Run
`main.py` to see your functions in action.
