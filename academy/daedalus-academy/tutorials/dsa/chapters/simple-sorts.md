# Simple Sorting

Sorting puts items in order. Simple sorts are O(n²): fine for small lists and the best way to understand the ideas behind faster ones.

## Bubble sort

Repeatedly swap neighbours that are in the wrong order. After each pass, the largest remaining item has "bubbled" to the end.

```python run
def bubble_sort(a):
    a = a[:]
    for end in range(len(a) - 1, 0, -1):
        swapped = False
        for i in range(end):
            if a[i] > a[i + 1]:
                a[i], a[i + 1] = a[i + 1], a[i]
                swapped = True
        print("pass:", a)
        if not swapped:               # already sorted: stop early
            break
    return a

bubble_sort([5, 1, 4, 2, 8])
```

```output
pass: [1, 4, 2, 5, 8]
pass: [1, 2, 4, 5, 8]
pass: [1, 2, 4, 5, 8]
```

## Selection sort

Find the smallest remaining item and swap it into place.

```python run
def selection_sort(a):
    a = a[:]
    for i in range(len(a)):
        smallest = min(range(i, len(a)), key=a.__getitem__)
        a[i], a[smallest] = a[smallest], a[i]
        print(f"place {i}:", a)
    return a

selection_sort([29, 10, 14, 37, 13])
```

```output
place 0: [10, 29, 14, 37, 13]
place 1: [10, 13, 14, 37, 29]
place 2: [10, 13, 14, 37, 29]
place 3: [10, 13, 14, 29, 37]
place 4: [10, 13, 14, 29, 37]
```

## Insertion sort

Take each item and insert it into the already-sorted part on its left, like sorting cards in your hand.

![Insertion sort: shift larger items right, drop the card into the gap](images/insertion.svg)

```python run
def insertion_sort(a):
    a = a[:]
    for i in range(1, len(a)):
        card = a[i]
        j = i - 1
        while j >= 0 and a[j] > card:  # shift bigger items right
            a[j + 1] = a[j]
            j -= 1
        a[j + 1] = card
        print(f"insert {card}:", a)
    return a

insertion_sort([7, 3, 5, 1])
```

```output
insert 3: [3, 7, 5, 1]
insert 5: [3, 5, 7, 1]
insert 1: [1, 3, 5, 7]
```

Insertion sort is O(n) on data that is already nearly sorted, which is why real libraries use it for small pieces.

## Comparing them

| Algorithm | Best | Worst | Stable | Notes |
|---|---|---|---|---|
| Bubble | O(n) | O(n²) | yes | mainly for teaching |
| Selection | O(n²) | O(n²) | no | fewest swaps |
| Insertion | O(n) | O(n²) | yes | fast on small or nearly sorted data |

A **stable** sort keeps equal items in their original order, which matters when sorting by one field after another:

```python run
people = [("Ada", 36), ("Alan", 41), ("Grace", 36), ("Linus", 41)]
by_age = sorted(people, key=lambda p: p[1])     # Python's sort is stable
print(by_age)
```

```output
[('Ada', 36), ('Grace', 36), ('Alan', 41), ('Linus', 41)]
```

Ada stays before Grace and Alan before Linus, because that was their original order.

```quiz
? What is the worst-case complexity of insertion sort?
- O(n)
- O(n log n)
* O(n²)

? Which simple sort is fast on nearly sorted data?
* Insertion sort
- Selection sort
- None of them

? What does stable mean for a sort?
* Equal items keep their original relative order
- It never crashes
- It uses no extra memory
```
