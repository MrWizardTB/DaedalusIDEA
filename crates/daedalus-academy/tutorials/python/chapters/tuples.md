# Tuples

A tuple is an ordered collection like a list, but it is *immutable*: once created it cannot change. Tuples are written with parentheses, or simply with commas.

```python run
point = (3, 4)
rgb = 255, 128, 0
single = (42,)
print(point, rgb, single)
print(type(single), type((42)))
```

```output
(3, 4) (255, 128, 0) (42,)
<class 'tuple'> <class 'int'>
```

A one-item tuple needs a trailing comma: `(42)` is just the number 42 in parentheses.

## Reading a tuple

Indexing, slicing, `len()`, `in` and loops work exactly as with lists:

```python run
week = ("Mon", "Tue", "Wed", "Thu", "Fri")
print(week[0], week[-1], week[1:3])
print(len(week), "Sat" in week)
print(week.index("Wed"), week.count("Mon"))
```

```output
Mon Fri ('Tue', 'Wed')
5 False
2 1
```

Trying to change one is an error:

```python run
point = (3, 4)
try:
    point[0] = 10
except TypeError as error:
    print("TypeError:", error)
```

```output
TypeError: 'tuple' object does not support item assignment
```

## Why use tuples?

- **Fixed records.** A tuple says "these values belong together and will not change": a coordinate, a date, an RGB colour.
- **Dictionary keys.** Tuples can be keys in a dictionary; lists cannot.
- **Returning several values.** `return a, b` returns a tuple.
- **Slightly faster and smaller** than lists.

```python run
distances = {("Paris", "Lyon"): 465, ("Paris", "Nice"): 930}
print(distances[("Paris", "Nice")])
```

```output
930
```

## Unpacking

Tuple unpacking assigns each item to its own name:

```python run
person = ("Grace", "Hopper", 1906)
first, last, born = person
print(f"{first} {last} ({born})")

for name, score in [("Ada", 9), ("Alan", 8)]:
    print(name, score)
```

```output
Grace Hopper (1906)
Ada 9
Alan 8
```

## Named tuples

`collections.namedtuple` gives the positions names, which makes code easier to read:

```python run
from collections import namedtuple

Point = namedtuple("Point", ["x", "y"])
p = Point(3, 4)
print(p.x, p.y)
print(p)
```

```output
3 4
Point(x=3, y=4)
```

```quiz
? How do you write a tuple with the single value 5?
- (5)
* (5,)
- tuple 5

? Which of these can be a dictionary key?
* (1, 2)
- [1, 2]
> Keys must be immutable; tuples are, lists are not.

? What happens on `t = (1, 2); t[0] = 9`?
- t becomes (9, 2)
* A TypeError is raised
- A new tuple is created
```
