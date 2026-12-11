# Sets

A set is an unordered collection of **unique** values. Sets are perfect for removing duplicates and for questions like "which items are in both groups?".

```python run
colors = {"red", "green", "blue", "red"}
print(len(colors))
print("green" in colors)

numbers = [3, 1, 3, 2, 1]
print(sorted(set(numbers)))
```

```output
3
True
[1, 2, 3]
```

Sets have no positions, so `colors[0]` is an error, and their printed order is not guaranteed. That is why the examples use `sorted()` before printing.

An empty set is written `set()`, because `{}` is an empty dictionary.

## Adding and removing

```python run
tags = set()
tags.add("python")
tags.add("tutorial")
tags.add("python")
print(sorted(tags))

tags.discard("tutorial")
tags.discard("not there")
print(tags)
```

```output
['python', 'tutorial']
{'python'}
```

`discard()` ignores missing values; `remove()` raises a `KeyError` for them.

## Set operations

| Operator | Method | Result |
|---|---|---|
| `a \| b` | `a.union(b)` | Items in either set |
| `a & b` | `a.intersection(b)` | Items in both |
| `a - b` | `a.difference(b)` | Items in `a` but not `b` |
| `a ^ b` | `a.symmetric_difference(b)` | Items in exactly one |

```python run
python_devs = {"ada", "guido", "tim"}
rust_devs = {"graydon", "tim", "ada"}

print(sorted(python_devs | rust_devs))
print(sorted(python_devs & rust_devs))
print(sorted(python_devs - rust_devs))
print(sorted(python_devs ^ rust_devs))
```

```output
['ada', 'graydon', 'guido', 'tim']
['ada', 'tim']
['guido']
['graydon', 'guido']
```

## Subsets

```python run
required = {"name", "email"}
given = {"name", "email", "phone"}
print(required <= given)
print(required.issubset(given))
print(given.isdisjoint({"age"}))
```

```output
True
True
True
```

## frozenset

A `frozenset` is an immutable set, so it can be a dictionary key or an item of another set:

```python run
pair = frozenset({"a", "b"})
seen = {pair}
print(frozenset({"b", "a"}) in seen)
```

```output
True
```

```quiz
? What is `len({1, 1, 2, 2, 3})`?
- 5
* 3
- 2

? How do you create an empty set?
- {}
* set()
- []
> `{}` creates an empty dictionary.

? What is `{1, 2, 3} & {2, 3, 4}`?
- {1, 2, 3, 4}
* {2, 3}
- {1, 4}
```
