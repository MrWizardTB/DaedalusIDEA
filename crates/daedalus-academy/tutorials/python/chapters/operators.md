# Operators

Operators combine values into new values. You met the arithmetic ones in *Numbers and Math*; this chapter covers the rest.

## Comparison operators

Comparisons produce `True` or `False`.

| Operator | Meaning |
|---|---|
| `==` | Equal to |
| `!=` | Not equal to |
| `<`, `<=` | Less than (or equal) |
| `>`, `>=` | Greater than (or equal) |

```python run
age = 17
print(age >= 18)
print(age == 17, age != 17)
print(1 < age < 20)
print("apple" < "banana")
```

```output
False
True False
True
True
```

Comparisons can be *chained*: `1 < age < 20` means `1 < age and age < 20`. Strings compare alphabetically (by character code).

## Logical operators

`and`, `or` and `not` combine conditions.

```python run
sunny = True
warm = False
print(sunny and warm)
print(sunny or warm)
print(not warm)
```

```output
False
True
True
```

`and` and `or` *short-circuit*: they stop as soon as the answer is known, and return one of their operands:

```python run
name = ""
print(name or "anonymous")
print(0 and 1 / 0)
```

```output
anonymous
0
```

The second line never divides by zero, because `0 and ...` is already false.

## Assignment operators

`x += 3` is short for `x = x + 3`. Every arithmetic operator has one: `-=`, `*=`, `/=`, `//=`, `%=`, `**=`.

```python run
count = 10
count += 5
count *= 2
count //= 3
print(count)
```

```output
10
```

## Identity and membership

- `is` checks whether two names refer to **the same object**; `==` checks whether the values are **equal**.
- `in` checks whether a value is in a collection.

```python run
a = [1, 2]
b = [1, 2]
print(a == b, a is b)
print(2 in a, 5 not in a)

result = None
print(result is None)
```

```output
True False
True True
True
```

Use `is` only for `None`, `True` and `False`; compare everything else with `==`.

## Precedence

When an expression mixes operators, Python applies them in this order, highest first: `**`, then `*` `/` `//` `%`, then `+` `-`, then comparisons, then `not`, `and`, `or`. Use parentheses whenever it helps the reader.

```python run
print(2 + 3 * 4)
print((2 + 3) * 4)
print(2 ** 3 ** 2)
```

```output
14
20
512
```

`**` groups from the right, so `2 ** 3 ** 2` is `2 ** 9`.

```quiz
? What is `not (5 > 3)`?
- True
* False

? What does `"" or "default"` evaluate to?
- ""
* "default"
- True
> `or` returns the first truthy operand, or the last one.

? Which comparison should you use to test for None?
- x == None
* x is None
- x = None
```
