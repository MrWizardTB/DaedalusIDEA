# Iterators and Generators

A `for` loop works with lists, strings, files and dictionaries because they are all *iterable*. This chapter shows how iteration works underneath, and how *generators* let you produce values lazily, one at a time.

## Iterators

`iter()` gets an iterator from an iterable, and `next()` asks it for the next value. When there are no more values, it raises `StopIteration`, which is how a `for` loop knows to stop.

```python run
it = iter(["a", "b"])
print(next(it))
print(next(it))
try:
    next(it)
except StopIteration:
    print("no more items")
```

```output
a
b
no more items
```

## Generator functions

A function that contains `yield` is a *generator function*. Calling it does not run the body; it returns a generator. Each `next()` runs the body until the next `yield`, then pauses there.

```python run
def countdown(n):
    while n > 0:
        yield n
        n -= 1
    print("lift-off")

for value in countdown(3):
    print(value)
```

```output
3
2
1
lift-off
```

## Why generators?

Generators produce values **on demand**, so they use almost no memory, even for huge or endless sequences:

```python run
def fibonacci():
    a, b = 0, 1
    while True:
        yield a
        a, b = b, a + b

for i, n in enumerate(fibonacci()):
    if i == 10:
        break
    print(n, end=" ")
print()
```

```output
0 1 1 2 3 5 8 13 21 34 
```

## Pipelines

Generators can feed each other, so data flows through several steps without building intermediate lists:

```python run
def read_numbers(lines):
    for line in lines:
        yield int(line)

def only_even(numbers):
    for n in numbers:
        if n % 2 == 0:
            yield n

lines = ["4", "7", "10", "13", "22"]
print(sum(only_even(read_numbers(lines))))
```

```output
36
```

## itertools

The `itertools` module is full of building blocks for iteration:

```python run
import itertools

print(list(itertools.islice(itertools.count(10, 5), 4)))
print(list(itertools.chain([1, 2], (3, 4))))
print(list(itertools.combinations("abc", 2)))
for key, group in itertools.groupby("aaabbc"):
    print(key, len(list(group)))
```

```output
[10, 15, 20, 25]
[1, 2, 3, 4]
[('a', 'b'), ('a', 'c'), ('b', 'c')]
a 3
b 2
c 1
```

## Making a class iterable

A class becomes iterable when `__iter__` returns an iterator; writing `__iter__` as a generator is the easiest way:

```python run
class Playlist:
    def __init__(self, *songs):
        self.songs = songs

    def __iter__(self):
        for song in self.songs:
            yield song.title()

for song in Playlist("yesterday", "imagine"):
    print(song)
```

```output
Yesterday
Imagine
```

```quiz
? What makes a function a generator function?
- It returns a list
* It contains `yield`
- Its name starts with gen_

? What does calling a generator function return?
- The first yielded value
* A generator object; the body has not run yet
- None

? Which exception ends an iterator?
- EndOfIteration
* StopIteration
- IndexError
```
