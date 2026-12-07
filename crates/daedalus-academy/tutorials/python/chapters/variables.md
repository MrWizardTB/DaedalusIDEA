# Variables

A variable is a name that refers to a value. You create one by *assigning* a value with `=`; there is no separate declaration step.

```python run
city = "Lisbon"
population = 545_000
print(city, "has about", population, "people")
```

```output
Lisbon has about 545000 people
```

Underscores in numbers like `545_000` are only for readability; Python ignores them.

## Changing a variable

Assigning again makes the name refer to a new value. The value can even be of a different type.

```python run
score = 10
score = score + 5
print(score)

score = "fifteen"
print(score)
```

```output
15
fifteen
```

## Naming rules and conventions

- Names may use letters, digits and `_`, and cannot start with a digit.
- Use **snake_case** for variables and functions: `user_name`, `total_price`.
- Use **UPPER_CASE** for values that should not change: `MAX_SIZE = 100`.
- Choose names that say what the value *means*: `seconds_left` beats `s`.

## Several assignments at once

Python can assign several names in one line, and swap two values without a temporary variable:

```python run
x, y, z = 1, 2, 3
print(x, y, z)

a = b = 0
print(a, b)

x, y = y, x
print(x, y)
```

```output
1 2 3
0 0
2 1
```

## Variables are labels, not boxes

A variable does not *contain* a value; it points at one. Two names can point at the same object. For numbers and strings this never surprises you, but for lists it matters:

```python run
first = [1, 2, 3]
second = first          # the same list, a second name
second.append(4)
print(first)
```

```output
[1, 2, 3, 4]
```

We come back to this in the chapter on lists.

## Deleting a name

`del` removes a name. Using it afterwards is an error:

```python run
temp = 42
del temp
print("temp" in dir())
```

```output
False
```

```quiz
? Which line creates a variable called `age` with the value 30?
- int age = 30
- let age = 30
* age = 30

? After `x, y = 5, 9` and then `x, y = y, x`, what is `x`?
- 5
* 9
- An error
> The right side is built first, `(9, 5)`, then unpacked into `x` and `y`.

? Which name follows Python's convention for a variable?
- TotalPrice
* total_price
- totalprice!
```
