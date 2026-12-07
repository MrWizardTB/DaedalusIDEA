# Classes and Objects

A *class* is a blueprint for creating *objects*. An object bundles data (its *attributes*) with the functions that work on that data (its *methods*). Every value in Python is an object: strings, lists and even functions.

## Defining a class

```python run
class Dog:
    def __init__(self, name, age):
        self.name = name
        self.age = age

    def bark(self):
        return f"{self.name} says woof!"

rex = Dog("Rex", 3)
fido = Dog("Fido", 5)
print(rex.bark())
print(fido.name, fido.age)
```

```output
Rex says woof!
Fido 5
```

- `__init__` is the *constructor*: it runs when you create an object and sets up its attributes.
- `self` is the object the method was called on. Python passes it automatically: `rex.bark()` calls `Dog.bark(rex)`.
- Class names use **CapitalizedWords** by convention.

## Changing state

Methods can change an object's attributes:

```python run
class Counter:
    def __init__(self):
        self.count = 0

    def increment(self, by=1):
        self.count += by

c = Counter()
c.increment()
c.increment(5)
print(c.count)
```

```output
6
```

## Class attributes

An attribute defined in the class body is shared by every object of the class:

```python run
class Circle:
    pi = 3.14159

    def __init__(self, radius):
        self.radius = radius

    def area(self):
        return round(Circle.pi * self.radius ** 2, 2)

print(Circle(1).area(), Circle(2).area())
print(Circle.pi)
```

```output
3.14 12.57
3.14159
```

## Special methods

Methods with double underscores (*dunder* methods) let your objects work with Python's built-in operations:

```python run
class Vector:
    def __init__(self, x, y):
        self.x, self.y = x, y

    def __repr__(self):
        return f"Vector({self.x}, {self.y})"

    def __add__(self, other):
        return Vector(self.x + other.x, self.y + other.y)

    def __eq__(self, other):
        return (self.x, self.y) == (other.x, other.y)

    def __len__(self):
        return 2

a = Vector(1, 2)
b = Vector(3, 4)
print(a + b)
print(a == Vector(1, 2), len(a))
```

```output
Vector(4, 6)
True 2
```

| Method | Used by |
|---|---|
| `__repr__`, `__str__` | `repr()`, `print()`, `str()` |
| `__eq__`, `__lt__` | `==`, `<` (and sorting) |
| `__add__`, `__mul__` | `+`, `*` |
| `__len__` | `len()` |
| `__iter__` | `for` loops |

## Properties

`@property` makes a method look like an attribute, which is useful for computed values and for checking new values:

```python run
class Temperature:
    def __init__(self, celsius):
        self.celsius = celsius

    @property
    def fahrenheit(self):
        return self.celsius * 9 / 5 + 32

t = Temperature(25)
print(t.fahrenheit)
t.celsius = 100
print(t.fahrenheit)
```

```output
77.0
212.0
```

## Data classes

For classes that mainly hold data, `@dataclass` writes `__init__`, `__repr__` and `__eq__` for you:

```python run
from dataclasses import dataclass

@dataclass
class Book:
    title: str
    pages: int
    read: bool = False

b = Book("Dune", 412)
print(b)
print(b == Book("Dune", 412))
```

```output
Book(title='Dune', pages=412, read=False)
True
```

```quiz
? What is `self` in a method?
- The class itself
* The object the method was called on
- A reserved word you must never use

? Which method runs when an object is created?
- __new_object__
* __init__
- __create__

? Which method controls what `print(obj)` shows when no `__str__` is defined?
* __repr__
- __print__
- __show__
```
