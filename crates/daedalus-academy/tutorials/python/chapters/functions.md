# Functions

A function is a named block of code that you can run ("call") whenever you need it. Functions let you write something once, give it a clear name, and reuse it.

## Defining and calling

```python run
def greet(name):
    print(f"Hello, {name}!")

greet("Ada")
greet("Grace")
```

```output
Hello, Ada!
Hello, Grace!
```

`def` starts the definition, `name` is a *parameter*, and `"Ada"` is the *argument* passed in the call.

## Returning a value

`return` sends a result back to the caller. A function without `return` returns `None`.

```python run
def area(width, height):
    return width * height

room = area(4, 5)
print(room)
print(area(2, 3) + area(1, 1))
```

```output
20
7
```

A function can return several values as a tuple:

```python run
def min_max(numbers):
    return min(numbers), max(numbers)

low, high = min_max([7, 2, 9, 4])
print(low, high)
```

```output
2 9
```

## Default and keyword arguments

Parameters can have default values, and arguments can be passed by name in any order:

```python run
def power(base, exponent=2):
    return base ** exponent

print(power(5))
print(power(2, 10))
print(power(exponent=3, base=4))
```

```output
25
1024
64
```

> Never use a mutable value such as `[]` as a default: it is created once and shared between calls. Use `None` and create the list inside the function.

## Any number of arguments

`*args` collects extra positional arguments into a tuple; `**kwargs` collects extra keyword arguments into a dictionary:

```python run
def total(*numbers):
    return sum(numbers)

def describe(**details):
    for key, value in details.items():
        print(f"{key} = {value}")

print(total(1, 2, 3, 4))
describe(name="Daedalus", kind="IDE")
```

```output
10
name = Daedalus
kind = IDE
```

## Scope

Variables created inside a function are *local*: they exist only while it runs and do not change variables with the same name outside.

```python run
x = "global"

def show():
    x = "local"
    print("inside:", x)

show()
print("outside:", x)
```

```output
inside: local
outside: global
```

## Lambda functions

A `lambda` is a small anonymous function written as one expression. It is often passed to functions like `sorted()`:

```python run
words = ["kiwi", "fig", "banana", "apple"]
print(sorted(words, key=lambda w: len(w)))

square = lambda n: n * n
print(square(9))
```

```output
['fig', 'kiwi', 'apple', 'banana']
81
```

## Recursion

A function may call itself. Each call must get closer to a *base case* that stops the recursion:

```python run
def factorial(n):
    if n <= 1:
        return 1
    return n * factorial(n - 1)

print(factorial(6))
```

```output
720
```

```quiz
? What does a function return if it has no `return` statement?
- 0
* None
- An empty string

? Given `def f(a, b=10): return a + b`, what is `f(5)`?
- 5
* 15
- An error, b is missing

? What does `*args` collect?
* Extra positional arguments, as a tuple
- Extra keyword arguments, as a dict
- Every argument, as a list
```
