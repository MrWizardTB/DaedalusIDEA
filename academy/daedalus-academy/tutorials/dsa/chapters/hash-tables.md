# Hash Tables

A **hash table** maps keys to values with O(1) average lookup, insert and delete. Python's `dict` and `set` are hash tables, and they are probably the most useful data structure in everyday programming.

## How it works

1. A **hash function** turns the key into a number.
2. That number, modulo the table size, picks a **bucket**.
3. The value is stored in that bucket.

![The hash of a key picks a bucket; colliding keys share a bucket](images/hash.svg)

```python run
def bucket_of(key, size=8):
    h = sum(ord(c) * 31 ** i for i, c in enumerate(key))   # a simple string hash
    return h % size

for key in ["apple", "banana", "cherry", "date", "fig"]:
    print(f"{key:7} → bucket {bucket_of(key)}")
```

```output
apple   → bucket 2
banana  → bucket 3
cherry  → bucket 7
date    → bucket 2
fig     → bucket 4
```

Python's built-in `hash()` of a string changes between runs (a protection against attacks), which is why this example uses its own function.

## Collisions

Two keys can land in the same bucket. **Separate chaining** keeps a small list in each bucket:

```python run
class HashMap:
    def __init__(self, size=4):
        self.buckets = [[] for _ in range(size)]
        self.count = 0

    def _bucket(self, key):
        h = sum(ord(c) * 31 ** i for i, c in enumerate(key))
        return self.buckets[h % len(self.buckets)]

    def put(self, key, value):
        bucket = self._bucket(key)
        for pair in bucket:
            if pair[0] == key:
                pair[1] = value                 # update
                return
        bucket.append([key, value])
        self.count += 1
        if self.count > 2 * len(self.buckets):  # too full: grow and rehash
            old = [p for b in self.buckets for p in b]
            self.buckets = [[] for _ in range(len(self.buckets) * 2)]
            self.count = 0
            for k, v in old:
                self.put(k, v)

    def get(self, key, default=None):
        for k, v in self._bucket(key):
            if k == key:
                return v
        return default

m = HashMap()
for i, word in enumerate("the quick brown fox jumps over the lazy dog".split()):
    m.put(word, i)
print(m.get("fox"), m.get("the"), m.get("cat", "missing"))
print("buckets:", len(m.buckets), "entries:", m.count)
print("longest chain:", max(len(b) for b in m.buckets))
```

```output
3 6 missing
buckets: 4 entries: 8
longest chain: 3
```

Keeping the table at most a few entries per bucket (the **load factor**) keeps chains short, so operations stay O(1) on average. In the worst case (every key in one bucket) they become O(n).

## Using dict and set well

```python run
from collections import Counter, defaultdict

words = "to be or not to be that is the question".split()

counts = Counter(words)
print(counts.most_common(2))

by_letter = defaultdict(list)
for w in words:
    by_letter[w[0]].append(w)
print(by_letter["t"])

a, b = set("hello"), set("world")
print(sorted(a & b), sorted(a - b))
```

```output
[('to', 2), ('be', 2)]
['to', 'to', 'that', 'the']
['l', 'o'] ['e', 'h']
```

## Classic use: two-sum in O(n)

Find two numbers that add up to a target. Instead of checking every pair (O(n²)), remember the numbers already seen:

```python run
def two_sum(nums, target):
    seen = {}                           # value → index
    for i, x in enumerate(nums):
        if target - x in seen:
            return seen[target - x], i
        seen[x] = i
    return None

print(two_sum([2, 7, 11, 15], 9))
print(two_sum([3, 2, 4], 6))
print(two_sum([1, 2], 7))
```

```output
(0, 1)
(1, 2)
None
```

Keys must be **hashable** (immutable): strings, numbers and tuples work; lists and dicts cannot be keys.

```quiz
? What is the average cost of a dict lookup?
* O(1)
- O(log n)
- O(n)

? What happens when two keys land in the same bucket?
* A collision: both are stored, for example in a chain
- The older key is lost
- Python raises an error

? Why can't a list be a dict key?
* Lists are mutable, so their hash could change
- Lists are too large
- Only strings can be keys
```
