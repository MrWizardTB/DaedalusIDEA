# Lists

A list is an ordered collection of values that you can change. Lists are written with square brackets and may hold values of any type, even a mix.

```python run
primes = [2, 3, 5, 7, 11]
mixed = ["text", 42, 3.5, True, None]
empty = []
print(primes, len(primes))
print(mixed[0], mixed[-1])
print(empty)
```

```output
[2, 3, 5, 7, 11] 5
text None
[]
```

## Indexing and slicing

Lists use the same positions and slices as strings:

```python run
letters = ["a", "b", "c", "d", "e"]
print(letters[1], letters[-2])
print(letters[1:3], letters[:2], letters[3:])
print(letters[::2])
```

```output
b d
['b', 'c'] ['a', 'b'] ['d', 'e']
['a', 'c', 'e']
```

## Changing a list

Unlike strings, lists are *mutable*: you can replace, add and remove items.

```python run
todo = ["write", "test"]
todo[0] = "design"
todo.append("ship")
todo.insert(1, "write")
print(todo)

todo.remove("test")
last = todo.pop()
print(last, todo)

todo.extend(["rest", "repeat"])
print(todo)
```

```output
['design', 'write', 'test', 'ship']
ship ['design', 'write']
['design', 'write', 'rest', 'repeat']
```

## Useful methods and functions

| Call | What it does |
|---|---|
| `lst.append(x)` | Add `x` at the end |
| `lst.insert(i, x)` | Insert `x` before position `i` |
| `lst.pop(i)` | Remove and return the item at `i` (default: last) |
| `lst.remove(x)` | Remove the first `x` |
| `lst.index(x)` | Position of the first `x` |
| `lst.count(x)` | How many times `x` appears |
| `lst.sort()` | Sort in place |
| `sorted(lst)` | A new sorted list |
| `lst.reverse()` | Reverse in place |

```python run
scores = [70, 95, 82, 95, 60]
print(sorted(scores))
print(sorted(scores, reverse=True)[:3])
print(scores.count(95), scores.index(82))
print(sum(scores) / len(scores))
```

```output
[60, 70, 82, 95, 95]
[95, 95, 82]
2 2
80.4
```

## Copying a list

Assigning a list to another name does **not** copy it; both names refer to the same list. Use `.copy()` or a slice for a real copy:

```python run
original = [1, 2, 3]
alias = original
copy = original.copy()
original.append(4)
print(alias)
print(copy)
```

```output
[1, 2, 3, 4]
[1, 2, 3]
```

## Lists of lists

A list can contain lists, which is a simple way to store a grid:

```python run
grid = [
    [1, 2, 3],
    [4, 5, 6],
]
print(grid[1][2])
for row in grid:
    print(sum(row))
```

```output
6
6
15
```

## Unpacking

```python run
first, *middle, last = [10, 20, 30, 40, 50]
print(first, middle, last)
```

```output
10 [20, 30, 40] 50
```

```quiz
? What does `[1, 2, 3].append([4, 5])` put at the end of the list?
- 4 and 5 as two items
* One item: the list [4, 5]
- Nothing, it is an error
> `append` adds one item. Use `extend` to add each element.

? What is the difference between `lst.sort()` and `sorted(lst)`?
* `sort()` changes the list in place; `sorted()` returns a new list
- `sorted()` changes the list in place; `sort()` returns a new list
- There is no difference

? After `b = a` and `a.append(1)`, does `b` contain 1?
* Yes, `a` and `b` are the same list
- No, `b` is a copy
```
