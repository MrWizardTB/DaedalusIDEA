# Big-O and Complexity

Two programs can give the same answer while one takes a second and the other a week. **Algorithm analysis** predicts how the running time (or memory) grows as the input grows, so you can pick the approach that still works when the data gets big.

## Counting steps

Instead of timing code, which depends on the machine, count the basic steps as a function of the input size *n*:

```python run
def count_linear(n):
    steps = 0
    for _ in range(n):
        steps += 1
    return steps

def count_quadratic(n):
    steps = 0
    for _ in range(n):
        for _ in range(n):
            steps += 1
    return steps

for n in [10, 100, 1000]:
    print(f"n={n:5}  linear={count_linear(n):8}  quadratic={count_quadratic(n):9}")
```

```output
n=   10  linear=      10  quadratic=      100
n=  100  linear=     100  quadratic=    10000
n= 1000  linear=    1000  quadratic=  1000000
```

Ten times more data makes the linear loop 10× slower and the nested loop 100× slower.

## Big-O notation

**Big-O** describes the growth rate, ignoring constant factors and smaller terms: `3n² + 5n + 2` is O(n²).

![How common complexities grow](images/growth.svg)

| Big-O | Name | Example |
|---|---|---|
| O(1) | constant | read `list[i]`, look up a dict key |
| O(log n) | logarithmic | binary search |
| O(n) | linear | scan a list once |
| O(n log n) | linearithmic | good sorting algorithms |
| O(n²) | quadratic | compare every pair |
| O(2ⁿ) | exponential | try every subset |

```python run
import math

print(f"{'n':>8} {'log n':>6} {'n log n':>9} {'n²':>14} {'2^n':>10}")
for n in [10, 1_000, 1_000_000]:
    two_n = f"{2**n:.1e}" if n < 1000 else "too big"
    print(f"{n:>8} {math.log2(n):6.1f} {n * math.log2(n):9.0f} {n*n:14} {two_n:>10}")
```

```output
       n  log n   n log n             n²        2^n
      10    3.3        33            100    1.0e+03
    1000   10.0      9966        1000000    too big
 1000000   19.9  19931569  1000000000000    too big
```

For a million items, an O(n log n) algorithm does about 20 million steps (a fraction of a second); an O(n²) one does a trillion.

## A real comparison: finding duplicates

```python run
def has_duplicate_slow(items):          # O(n²): compare every pair
    for i in range(len(items)):
        for j in range(i + 1, len(items)):
            if items[i] == items[j]:
                return True
    return False

def has_duplicate_fast(items):          # O(n): remember what we have seen
    seen = set()
    for x in items:
        if x in seen:
            return True
        seen.add(x)
    return False

data = [5, 3, 9, 1, 3]
print(has_duplicate_slow(data), has_duplicate_fast(data))
```

```output
True True
```

The fast version trades memory (the set) for time, a very common trade-off.

## Best, average, worst

Big-O usually describes the **worst case**. Searching a list is O(1) if the item happens to be first, but O(n) in the worst case. *Space complexity* uses the same notation for extra memory.

```quiz
? What is the Big-O of 4n² + 100n + 7?
* O(n²)
- O(4n²)
- O(n)

? If n doubles, roughly how much longer does an O(n²) algorithm take?
- Twice as long
* Four times as long
- The same

? Why is has_duplicate_fast faster?
* It uses a set, so each membership check is O(1) on average
- It returns earlier
- Python optimises it
```
