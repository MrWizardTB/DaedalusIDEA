# Classes and errors

A **class** bundles data with the functions that change it. `__init__`
sets up a new object; every method receives the object as `self`.

```python
class Counter:
    def __init__(self):
        self.value = 0

    def bump(self):
        self.value += 1
```

## Refusing bad input

When a request makes no sense, **raise an exception** instead of
returning a strange value. The caller can catch it with `try`/`except`:

```python
if amount <= 0:
    raise ValueError("amount must be positive")
```

**Your task:** make `Account` in `bank.py` keep its balance correct and
refuse impossible operations.
