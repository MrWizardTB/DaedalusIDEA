# Inheritance

Inheritance lets a new class reuse and extend an existing one. The new class (the *child* or *subclass*) gets every attribute and method of the *parent* (the *base class*), and can add or change behaviour.

```python run
class Animal:
    def __init__(self, name):
        self.name = name

    def speak(self):
        return "..."

    def introduce(self):
        return f"I am {self.name} and I say {self.speak()}"

class Cat(Animal):
    def speak(self):
        return "meow"

class Cow(Animal):
    def speak(self):
        return "moo"

for animal in [Cat("Tom"), Cow("Daisy"), Animal("Generic")]:
    print(animal.introduce())
```

```output
I am Tom and I say meow
I am Daisy and I say moo
I am Generic and I say ...
```

`Cat` *overrides* `speak()`, while `introduce()` is inherited unchanged. Calling the right `speak()` for each object is called *polymorphism*.

## super()

`super()` calls the parent's version of a method, typically to extend the constructor:

```python run
class Employee:
    def __init__(self, name, salary):
        self.name = name
        self.salary = salary

    def describe(self):
        return f"{self.name} earns {self.salary}"

class Manager(Employee):
    def __init__(self, name, salary, team):
        super().__init__(name, salary)
        self.team = team

    def describe(self):
        return super().describe() + f" and leads {len(self.team)} people"

m = Manager("Ada", 9000, ["Alan", "Grace"])
print(m.describe())
```

```output
Ada earns 9000 and leads 2 people
```

## Checking types

```python run
class Shape: pass
class Square(Shape): pass

sq = Square()
print(isinstance(sq, Square), isinstance(sq, Shape))
print(issubclass(Square, Shape), issubclass(Shape, Square))
```

```output
True True
True False
```

Every class ultimately inherits from `object`.

## Abstract base classes

An abstract class defines methods that subclasses **must** implement. Python refuses to create an object of a class that still has abstract methods:

```python run
from abc import ABC, abstractmethod
import math

class Shape(ABC):
    @abstractmethod
    def area(self):
        ...

class Circle(Shape):
    def __init__(self, r):
        self.r = r

    def area(self):
        return round(math.pi * self.r ** 2, 1)

print(Circle(2).area())
try:
    Shape()
except TypeError:
    print("Shape is abstract")
```

```output
12.6
Shape is abstract
```

## Composition over inheritance

Inheritance means "is a": a `Cat` *is an* `Animal`. When the relationship is "has a", store an object as an attribute instead. That is *composition*, and it often gives simpler code:

```python run
class Engine:
    def start(self):
        return "engine started"

class Car:
    def __init__(self):
        self.engine = Engine()

    def drive(self):
        return self.engine.start() + ", driving"

print(Car().drive())
```

```output
engine started, driving
```

```quiz
? How does a class `Dog` inherit from `Animal`?
- class Dog inherits Animal:
* class Dog(Animal):
- class Dog extends Animal:

? What does `super().__init__(name)` do inside a child's constructor?
* Runs the parent class's constructor
- Creates a new parent object
- Calls the child's own constructor again

? A `Library` has many `Book`s. Which relationship fits?
- Library inherits from Book
* Composition: a Library stores a list of Books
```
