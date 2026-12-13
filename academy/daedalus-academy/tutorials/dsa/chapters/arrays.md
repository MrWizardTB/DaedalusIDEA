# Arrays and Dynamic Arrays

An **array** stores elements next to each other in memory. Because every element has the same size, the address of element *i* is `start + i × size`, so reading any index takes O(1) time.

![An array is one block of memory; index i is at start + i × size](images/array.svg)

Python's `list` is a **dynamic array**: an array that grows when it fills up.

| Operation | Cost |
|---|---|
| `a[i]`, `a[i] = x` | O(1) |
| `a.append(x)` | O(1) amortised |
| `a.pop()` (last) | O(1) |
| `a.insert(0, x)`, `a.pop(0)` | O(n): everything shifts |
| `x in a` | O(n): a linear scan |

## Why append is cheap: amortised growth

When the array is full, it allocates a bigger block (about 1.125× in CPython, 2× in many languages) and copies everything. Copies are rare, so the **average** cost per append stays constant:

The exact growth factor is an implementation detail; what matters is that it is a *factor*, not a fixed step.

## Building our own dynamic array

```python run
class DynamicArray:
    def __init__(self):
        self.capacity = 1
        self.length = 0
        self.data = [None] * self.capacity
        self.copies = 0

    def append(self, value):
        if self.length == self.capacity:          # full: double the capacity
            self.capacity *= 2
            new = [None] * self.capacity
            for i in range(self.length):
                new[i] = self.data[i]
                self.copies += 1
            self.data = new
        self.data[self.length] = value
        self.length += 1

arr = DynamicArray()
for i in range(1000):
    arr.append(i)
print(arr.length, arr.capacity, arr.copies, f"{arr.copies / arr.length:.2f} copies per append")
```

```output
1000 1024 1023 1.02 copies per append
```

1000 appends caused about 1000 copies in total: on average about one copy per append, which is O(1) amortised.

## Inserting in the middle

```python run
def insert_at(a, index, value):
    a.append(None)                       # make room at the end
    moves = 0
    for i in range(len(a) - 1, index, -1):
        a[i] = a[i - 1]                  # shift right, one by one
        moves += 1
    a[index] = value
    return moves

a = list(range(10))
print(insert_at(a, 0, -1), "moves to insert at the front")
print(insert_at(a, len(a) - 1, 99), "move to insert near the end")
print(a)
```

```output
10 moves to insert at the front
1 move to insert near the end
[-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 99, 9]
```

## Two-dimensional arrays

A grid is a list of rows. Row-by-row loops are both natural and cache-friendly:

```python run
rows, cols = 3, 4
grid = [[r * cols + c for c in range(cols)] for r in range(rows)]
for row in grid:
    print(" ".join(f"{x:2}" for x in row))
print("sum of column 2:", sum(row[2] for row in grid))
```

```output
 0  1  2  3
 4  5  6  7
 8  9 10 11
sum of column 2: 18
```

Never write `[[0] * cols] * rows`: it repeats the **same** inner list, so changing one row changes them all.

```quiz
? Why is reading a[i] O(1)?
* Its address is computed directly from i
- Python caches every element
- The list is sorted

? What is the cost of a.insert(0, x) on a list of n items?
- O(1)
* O(n)
- O(log n)

? What does "amortised O(1)" mean for append?
* Occasional expensive resizes average out to constant time per append
- Every append is exactly one step
- Append never copies
```
