# Binary Search

Searching an unsorted list means checking every item: O(n). If the list is **sorted**, binary search halves the search range with each comparison: O(log n). A million items take at most 20 steps.

![Each comparison discards half of the remaining range](images/binary-search.svg)

```python run
def binary_search(a, target):
    lo, hi = 0, len(a) - 1
    steps = 0
    while lo <= hi:
        steps += 1
        mid = (lo + hi) // 2
        if a[mid] == target:
            return mid, steps
        if a[mid] < target:
            lo = mid + 1                  # target is in the right half
        else:
            hi = mid - 1                  # target is in the left half
    return -1, steps

data = list(range(0, 1_000_000, 3))       # 333,334 sorted numbers
print(binary_search(data, 299_997))
print(binary_search(data, 5))
print(binary_search(data, 4))
```

```output
(99999, 17)
(-1, 18)
(-1, 18)
```

## The bisect module

Python's `bisect` module does binary search for you, and also tells you **where** a value would go:

```python run
import bisect

cutoffs = [60, 70, 80, 90]                # 5 grade bands
grades = "FDCBA"
for s in [45, 60, 77, 95]:
    print(s, grades[bisect.bisect_right(cutoffs, s)])

sorted_list = [10, 20, 40]
bisect.insort(sorted_list, 30)            # insert and keep it sorted
print(sorted_list)
```

```output
45 F
60 D
77 C
95 A
[10, 20, 30, 40]
```

## Lower bound

Off-by-one mistakes are the classic binary-search bug. A **lower bound** finds the first position whose value is ≥ the target, which also handles duplicates and missing values cleanly:

```python run
def lower_bound(a, target):
    lo, hi = 0, len(a)                    # half-open range [lo, hi)
    while lo < hi:
        mid = (lo + hi) // 2
        if a[mid] < target:
            lo = mid + 1
        else:
            hi = mid
    return lo

a = [1, 3, 3, 3, 7, 9]
print([lower_bound(a, t) for t in [0, 3, 4, 9, 10]])
```

```output
[0, 1, 4, 5, 6]
```

## Binary search on the answer

Binary search works on anything **monotonic**, not only lists. Example: the integer square root, found by searching the range of possible answers:

```python run
def isqrt(n):
    lo, hi = 0, n
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if mid * mid <= n:
            lo = mid
        else:
            hi = mid - 1
    return lo

print([isqrt(n) for n in [0, 1, 15, 16, 17, 1_000_000, 10**20]])
```

```output
[0, 1, 3, 4, 4, 1000, 10000000000]
```

```quiz
? What does binary search require?
* Sorted data (or a monotonic condition)
- Unique values
- A linked list

? At most how many steps does binary search need for 1,000,000 items?
- 1,000
* About 20
- 500,000

? What does bisect_right(a, x) return?
* The position where x would be inserted after any equal items
- Whether x is in a
- The value right of x
```
