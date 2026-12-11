# Comprehensions

A comprehension builds a list, set or dictionary from another collection in a single, readable expression. It replaces the common pattern "make an empty list, loop, append".

## List comprehensions

These two pieces of code do the same thing:

```python run
squares = []
for n in range(6):
    squares.append(n * n)
print(squares)

squares = [n * n for n in range(6)]
print(squares)
```

```output
[0, 1, 4, 9, 16, 25]
[0, 1, 4, 9, 16, 25]
```

Read it as: "`n * n` **for** each `n` **in** `range(6)`".

## Filtering with if

Add `if` at the end to keep only some items:

```python run
words = ["apple", "Bob", "cat", "Dune", "egg"]
print([w for w in words if w[0].isupper()])
print([w.upper() for w in words if len(w) == 3])
print([n for n in range(20) if n % 7 == 0])
```

```output
['Bob', 'Dune']
['BOB', 'CAT', 'EGG']
[0, 7, 14]
```

To choose between two values for every item, put a conditional expression at the front instead:

```python run
print(["even" if n % 2 == 0 else "odd" for n in range(4)])
```

```output
['even', 'odd', 'even', 'odd']
```

## Dictionary and set comprehensions

```python run
names = ["ada", "grace", "linus"]
lengths = {name: len(name) for name in names}
print(lengths)

initials = {name[0].upper() for name in names + ["alan"]}
print(sorted(initials))

prices = {"tea": 2, "cake": 4}
print({item: price * 2 for item, price in prices.items()})
```

```output
{'ada': 3, 'grace': 5, 'linus': 5}
['A', 'G', 'L']
{'tea': 4, 'cake': 8}
```

## Nested loops

A comprehension can have several `for` parts, read left to right like nested loops:

```python run
pairs = [(x, y) for x in range(1, 3) for y in "ab"]
print(pairs)

matrix = [[1, 2, 3], [4, 5, 6]]
flat = [n for row in matrix for n in row]
print(flat)
```

```output
[(1, 'a'), (1, 'b'), (2, 'a'), (2, 'b')]
[1, 2, 3, 4, 5, 6]
```

## Generator expressions

With parentheses instead of brackets you get a *generator expression*: it produces values one at a time instead of building a list, which saves memory. It is ideal inside functions like `sum()`:

```python run
print(sum(n * n for n in range(1, 101)))
print(any(c.isdigit() for c in "abc3"))
```

```output
338350
True
```

> Keep comprehensions short. When one needs more than one condition or line, a normal loop is often clearer.

```quiz
? What does `[x * 2 for x in [1, 2, 3]]` produce?
* [2, 4, 6]
- [1, 2, 3, 1, 2, 3]
- 12

? What does `{n % 3 for n in range(6)}` produce?
- {0, 1, 2, 0, 1, 2}
* {0, 1, 2}
- [0, 1, 2]
> A set comprehension keeps each value once.

? Which builds the list of even numbers below 10?
- [n for n in range(10) while n % 2 == 0]
* [n for n in range(10) if n % 2 == 0]
- [if n % 2 == 0 for n in range(10)]
```
