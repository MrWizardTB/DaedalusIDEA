# Input and Output

Programs talk to the user by printing text and reading what the user types.

## More about print()

`print()` accepts any number of values, separates them with spaces and ends with a new line. The `sep` and `end` arguments change those.

```python run
print("a", "b", "c")
print("a", "b", "c", sep="-")
print("no new line", end=" | ")
print("same line")
print()
print("after an empty line")
```

```output
a b c
a-b-c
no new line | same line

after an empty line
```

## Formatting numbers

f-strings can format numbers for display:

```python run
price = 1234.5
ratio = 0.4567
print(f"{price:,.2f}")
print(f"{ratio:.1%}")
print(f"[{'left':<8}] [{'right':>8}] [{'mid':^8}]")
```

```output
1,234.50
45.7%
[left    ] [   right] [  mid   ]
```

## Reading input

`input()` shows a prompt, waits for the user to press Enter and returns what they typed **as a string**. In Daedalus the Run console has an input box for it.

```python run
name = input("What is your name? ")
print(f"Nice to meet you, {name}!")
```

Because `input()` always returns a string, convert it before doing maths:

```python run
years = int(input("How old are you? "))
print("Next year you will be", years + 1)
```

If the user types something that is not a number, `int()` raises a `ValueError`. The *Exceptions* chapter shows how to handle that.

## Printing to standard error

Error messages conventionally go to *standard error* instead of standard output:

```python run
import sys

print("normal output")
print("something went wrong", file=sys.stderr)
```

In the Run console, standard error is shown in red.

```quiz
? What type does `input()` return?
- int
* str
- It depends on what the user types

? What does `print(1, 2, 3, sep="")` print?
- 1 2 3
* 123
- 1,2,3

? Which f-string prints `3.50`?
- f"{3.5:2}"
* f"{3.5:.2f}"
- f"{3.5:%}"
```
