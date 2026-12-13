# Merge Sort and Quicksort

Both use **divide and conquer**: split the problem, solve the parts recursively, combine the answers. Both run in O(n log n) on average.

## Merge sort

Split the list in half, sort each half, then **merge** the two sorted halves by repeatedly taking the smaller front item.

![Split down to single items, then merge sorted halves back up](images/merge-sort.svg)

```python run
def merge(left, right):
    out, i, j = [], 0, 0
    while i < len(left) and j < len(right):
        if left[i] <= right[j]:          # <= keeps the sort stable
            out.append(left[i]); i += 1
        else:
            out.append(right[j]); j += 1
    return out + left[i:] + right[j:]

def merge_sort(a, depth=0):
    if len(a) <= 1:
        return a
    mid = len(a) // 2
    result = merge(merge_sort(a[:mid], depth + 1), merge_sort(a[mid:], depth + 1))
    print("  " * depth + f"merged {result}")
    return result

merge_sort([38, 27, 43, 3, 9, 82, 10])
```

```output
    merged [27, 43]
  merged [27, 38, 43]
    merged [3, 9]
    merged [10, 82]
  merged [3, 9, 10, 82]
merged [3, 9, 10, 27, 38, 43, 82]
```

There are log₂ n levels of splitting, and each level merges n items in total: O(n log n), always. The cost is O(n) extra memory.

## Quicksort

Pick a **pivot**, put smaller items on its left and larger on its right (partition), then sort both sides.

```python run
def quicksort(a):
    if len(a) <= 1:
        return a
    pivot = a[len(a) // 2]
    smaller = [x for x in a if x < pivot]
    equal   = [x for x in a if x == pivot]
    larger  = [x for x in a if x > pivot]
    print(f"pivot {pivot}: {smaller} {equal} {larger}")
    return quicksort(smaller) + equal + quicksort(larger)

print(quicksort([3, 6, 8, 10, 1, 2, 1]))
```

```output
pivot 10: [3, 6, 8, 1, 2, 1] [10] []
pivot 1: [] [1, 1] [3, 6, 8, 2]
pivot 8: [3, 6, 2] [8] []
pivot 6: [3, 2] [6] []
pivot 2: [] [2] [3]
[1, 1, 2, 3, 6, 8, 10]
```

Quicksort is O(n log n) on average but O(n²) when the pivots are consistently bad (for example, always the smallest item). Choosing a random or middle pivot makes that very unlikely. Real implementations partition **in place**, using no extra lists.

## In-place partition

```python run
def partition(a, lo, hi):               # Lomuto scheme, pivot = last item
    pivot = a[hi]
    i = lo
    for j in range(lo, hi):
        if a[j] < pivot:
            a[i], a[j] = a[j], a[i]
            i += 1
    a[i], a[hi] = a[hi], a[i]
    return i

def quicksort_inplace(a, lo=0, hi=None):
    if hi is None:
        hi = len(a) - 1
    if lo < hi:
        p = partition(a, lo, hi)
        quicksort_inplace(a, lo, p - 1)
        quicksort_inplace(a, p + 1, hi)

data = [9, 4, 7, 1, 8, 2, 6]
quicksort_inplace(data)
print(data)
```

```output
[1, 2, 4, 6, 7, 8, 9]
```

## What Python uses

`sorted()` and `list.sort()` use **Timsort** (since 3.11 a variant called Powersort): a merge sort that finds already-sorted runs and uses insertion sort for small pieces. It is stable and O(n log n). Use it; write your own sort only to learn.

```python run
words = ["banana", "Apple", "cherry", "apple"]
print(sorted(words))
print(sorted(words, key=str.lower))
print(sorted(words, key=lambda w: (len(w), w), reverse=True))
```

```output
['Apple', 'apple', 'banana', 'cherry']
['Apple', 'apple', 'banana', 'cherry']
['cherry', 'banana', 'apple', 'Apple']
```

```quiz
? What is merge sort's worst-case complexity?
* O(n log n)
- O(n²)
- O(n)

? When is quicksort slow?
* When pivots repeatedly split the list very unevenly
- When the list has duplicates
- When the list is short

? Which algorithm does Python's sorted() use?
- Quicksort
* Timsort (a merge/insertion sort hybrid)
- Bubble sort
```
