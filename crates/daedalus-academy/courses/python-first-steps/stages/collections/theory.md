# Lists and dictionaries

A **list** keeps items in order: `[3, 1, 2]`. A **dict** maps keys to
values: `{"apple": 2}`. `d.get(key, default)` reads a value without
failing when the key is missing.

```python
stock = {}
for fruit in ["apple", "pear", "apple"]:
    stock[fruit] = stock.get(fruit, 0) + 1
# {'apple': 2, 'pear': 1}
```

## Sorting with a key

`sorted(items, key=f)` orders items by `f(item)`. A tuple key sorts by
its first element, then the next:

```python
sorted(stock.items(), key=lambda p: (-p[1], p[0]))
```

**Your task:** complete `words.py`. Stage 1's `temperature.py` is solved
and stays in the project.
