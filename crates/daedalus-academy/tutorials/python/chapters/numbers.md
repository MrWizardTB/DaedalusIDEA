# Numbers and Math

Python has three number types: `int` for whole numbers, `float` for decimals and `complex` for complex numbers. Integers can be as large as memory allows.

```python run
print(2 ** 100)
```

```output
1267650600228229401496703205376
```

## Arithmetic

| Operator | Meaning | Example | Result |
|---|---|---|---|
| `+` | Add | `7 + 2` | `9` |
| `-` | Subtract | `7 - 2` | `5` |
| `*` | Multiply | `7 * 2` | `14` |
| `/` | Divide (always a float) | `7 / 2` | `3.5` |
| `//` | Floor division | `7 // 2` | `3` |
| `%` | Remainder | `7 % 2` | `1` |
| `**` | Power | `7 ** 2` | `49` |

```python run
minutes = 135
print(minutes // 60, "hours and", minutes % 60, "minutes")
print(10 / 5)
```

```output
2 hours and 15 minutes
2.0
```

## Floating point surprises

Floats are stored in binary, so some decimals cannot be represented exactly:

```python run
print(0.1 + 0.2)
print(round(0.1 + 0.2, 2))
print(0.1 + 0.2 == 0.3)
```

```output
0.30000000000000004
0.3
False
```

When exact decimal arithmetic matters, such as with money, use the `decimal` module, or count in whole cents.

## Useful built-in functions

```python run
print(abs(-8))
print(round(3.14159, 2))
print(max(4, 9, 2), min(4, 9, 2))
print(sum([1, 2, 3, 4]))
print(divmod(17, 5))
print(pow(2, 10))
```

```output
8
3.14
9 2
10
(3, 2)
1024
```

`round()` rounds halves to the nearest *even* number, so `round(2.5)` is `2` and `round(3.5)` is `4`.

## The math module

The `math` module has the functions you know from a scientific calculator:

```python run
import math

print(math.sqrt(81))
print(math.floor(2.7), math.ceil(2.1))
print(round(math.pi, 4))
print(math.factorial(5))
print(math.gcd(12, 18))
```

```output
9.0
2 3
3.1416
120
6
```

## Random numbers

`random` picks numbers for games and simulations. With a fixed *seed* the sequence is repeatable:

```python run
import random

random.seed(7)
print(random.randint(1, 6), random.randint(1, 6), random.randint(1, 6))
```

```quiz
? What is `17 // 5`?
* 3
- 3.4
- 2

? What is the type of `8 / 2`?
- int
* float
> The `/` operator always returns a float, here `4.0`.

? Which module provides `sqrt()`?
- numbers
* math
- calc
```
