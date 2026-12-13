# Heaps and Priority Queues

A **priority queue** always gives you the smallest (or largest) item next. A **binary heap** implements it efficiently:

| Operation | Cost |
|---|---|
| peek at the minimum | O(1) |
| push | O(log n) |
| pop the minimum | O(log n) |
| build from n items | O(n) |

A min-heap is a complete binary tree where every parent is ≤ its children, stored compactly in an array: the children of index *i* are at *2i + 1* and *2i + 2*.

![A heap is a tree stored in an array](images/heap.svg)

```python run
import heapq

tasks = []
heapq.heappush(tasks, (3, "write report"))
heapq.heappush(tasks, (1, "fix production bug"))
heapq.heappush(tasks, (2, "review pull request"))
heapq.heappush(tasks, (5, "tidy desk"))

print("heap array:", [p for p, _ in tasks])
while tasks:
    priority, task = heapq.heappop(tasks)
    print(priority, task)
```

```output
heap array: [1, 3, 2, 5]
1 fix production bug
2 review pull request
3 write report
5 tidy desk
```

Python's `heapq` is a min-heap. For a max-heap, push negated priorities.

## How push and pop work

```python run
def push(heap, x):
    heap.append(x)
    i = len(heap) - 1
    while i > 0 and heap[(i - 1) // 2] > heap[i]:      # sift up
        parent = (i - 1) // 2
        heap[i], heap[parent] = heap[parent], heap[i]
        i = parent

def pop(heap):
    top = heap[0]
    last = heap.pop()
    if heap:
        heap[0] = last
        i = 0
        while True:                                     # sift down
            smallest = i
            for c in (2 * i + 1, 2 * i + 2):
                if c < len(heap) and heap[c] < heap[smallest]:
                    smallest = c
            if smallest == i:
                break
            heap[i], heap[smallest] = heap[smallest], heap[i]
            i = smallest
    return top

h = []
for x in [7, 3, 9, 1, 5]:
    push(h, x)
    print("push", x, "→", h)
print([pop(h) for _ in range(5)])
```

```output
push 7 → [7]
push 3 → [3, 7]
push 9 → [3, 7, 9]
push 1 → [1, 3, 9, 7]
push 5 → [1, 3, 9, 7, 5]
[1, 3, 5, 7, 9]
```

Both operations move along one root-to-leaf path, whose length is log₂ n.

## Top-k and merging

```python run
import heapq

scores = {"ada": 91, "alan": 78, "grace": 99, "linus": 85, "margaret": 95}
print(heapq.nlargest(3, scores, key=scores.get))

a, b, c = [1, 4, 9], [2, 3, 10], [5, 6]
print(list(heapq.merge(a, b, c)))                   # merge sorted lists lazily

nums = [5, 1, 8, 3, 9, 2]
heapq.heapify(nums)                                 # O(n)
print(nums[0], sorted(nums))
```

```output
['grace', 'margaret', 'ada']
[1, 2, 3, 4, 5, 6, 9, 10]
1 [1, 2, 3, 5, 8, 9]
```

## Heap sort

Pushing everything and popping it back out sorts in O(n log n):

```python run
import heapq

def heap_sort(items):
    h = list(items)
    heapq.heapify(h)
    return [heapq.heappop(h) for _ in range(len(h))]

print(heap_sort([42, 7, 19, 3, 25, 11]))
```

```output
[3, 7, 11, 19, 25, 42]
```

Priority queues power schedulers, event simulations, Dijkstra's shortest-path algorithm (two chapters on) and "find the k largest" problems.

```quiz
? What is the cost of popping the minimum from a binary heap?
- O(1)
* O(log n)
- O(n)

? Where are the children of index i in an array heap?
* 2i + 1 and 2i + 2
- i + 1 and i + 2
- i * 2 and i * 3

? How do you make a max-heap with heapq?
* Push negated priorities
- Use heapq.maxheap
- Sort the list in reverse first
```
