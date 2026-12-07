# Dictionaries

A dictionary (`dict`) stores *key → value* pairs. You look values up by key instead of by position, which makes dictionaries ideal for records, settings and counting.

```python run
capitals = {"France": "Paris", "Japan": "Tokyo", "Kenya": "Nairobi"}
print(capitals["Japan"])
print(len(capitals))
```

```output
Tokyo
3
```

Keys must be immutable (strings, numbers, tuples) and unique. Values can be anything. Dictionaries remember the order in which keys were added.

## Adding, changing and removing

```python run
stock = {"apples": 10}
stock["pears"] = 4
stock["apples"] += 5
print(stock)

del stock["pears"]
removed = stock.pop("apples")
print(removed, stock)
```

```output
{'apples': 15, 'pears': 4}
15 {}
```

## Safe lookups

Reading a missing key with `[]` raises a `KeyError`. `get()` returns a default instead, and `in` checks first:

```python run
ages = {"Ada": 36}
print(ages.get("Ada"))
print(ages.get("Alan"))
print(ages.get("Alan", 0))
print("Alan" in ages)
```

```output
36
None
0
False
```

## Looping

```python run
prices = {"tea": 2.5, "coffee": 3.0, "juice": 4.0}

for item in prices:
    print(item)

for item, price in prices.items():
    print(f"{item}: {price:.2f}")

print(list(prices.keys()))
print(sum(prices.values()))
```

```output
tea
coffee
juice
tea: 2.50
coffee: 3.00
juice: 4.00
['tea', 'coffee', 'juice']
9.5
```

## Counting with a dictionary

A classic use: count how often each word appears.

```python run
text = "the cat and the hat and the bat"
counts = {}
for word in text.split():
    counts[word] = counts.get(word, 0) + 1
print(counts)
```

```output
{'the': 3, 'cat': 1, 'and': 2, 'hat': 1, 'bat': 1}
```

The `collections` module has a ready-made `Counter` for exactly this:

```python run
from collections import Counter

print(Counter("mississippi").most_common(2))
```

```output
[('i', 4), ('s', 4)]
```

## Nested dictionaries

```python run
users = {
    "ada": {"name": "Ada Lovelace", "langs": ["Analytical Engine"]},
    "guido": {"name": "Guido van Rossum", "langs": ["Python", "ABC"]},
}
print(users["guido"]["langs"][0])
```

```output
Python
```

## Merging

```python run
defaults = {"theme": "dark", "size": 12}
custom = {"size": 14}
print(defaults | custom)
```

```output
{'theme': 'dark', 'size': 14}
```

The `|` operator (Python 3.9+) builds a new dictionary; values from the right side win.

```quiz
? What does `d.get("missing", "none")` return when the key is missing?
- None
* "none"
- It raises KeyError

? Which can NOT be a dictionary key?
- "name"
- 42
* ["a", "b"]

? How do you loop over keys and values together?
- for k, v in d:
* for k, v in d.items():
- for k, v in d.pairs():
```
