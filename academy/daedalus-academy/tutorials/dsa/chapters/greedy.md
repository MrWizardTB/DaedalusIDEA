# Greedy Algorithms

A **greedy** algorithm makes the choice that looks best right now and never reconsiders it. When it works it is simple and fast, but it only works for problems with the right structure, so a greedy algorithm needs a proof (or at least a careful argument).

## Activity selection

Pick the largest number of meetings that do not overlap. Greedy rule: always take the meeting that **ends first**; it leaves the most room for the rest.

```python run
meetings = [("standup", 9, 10), ("design", 9, 12), ("review", 10, 11),
            ("lunch", 12, 13), ("1:1", 11, 12), ("demo", 11, 14), ("retro", 13, 14)]

chosen, free_from = [], 0
for name, start, end in sorted(meetings, key=lambda m: m[2]):
    if start >= free_from:
        chosen.append(name)
        free_from = end
print(chosen)
```

```output
['standup', 'review', '1:1', 'lunch', 'retro']
```

![Earliest end first leaves the most room for later meetings](images/intervals.svg)

## Making change (when it works)

For "canonical" coin systems such as 1, 5, 10, 25, the greedy rule "largest coin first" is optimal. For others it is not (see the previous chapter):

```python run
def greedy_change(coins, amount):
    result = []
    for c in sorted(coins, reverse=True):
        while amount >= c:
            result.append(c)
            amount -= c
    return result

print(greedy_change([1, 5, 10, 25], 63))
print(greedy_change([1, 3, 4], 6), "but [3, 3] is better")
```

```output
[25, 25, 10, 1, 1, 1]
[4, 1, 1] but [3, 3] is better
```

## Huffman coding

Huffman coding compresses text by giving frequent characters short bit codes. It greedily merges the two least frequent groups until one tree remains:

```python run
import heapq
from collections import Counter

def huffman(text):
    heap = [(n, i, ch) for i, (ch, n) in enumerate(sorted(Counter(text).items()))]
    heapq.heapify(heap)
    codes = {ch: "" for _, _, ch in heap}
    groups = {i: [ch] for _, i, ch in heap}
    next_id = len(heap)
    while len(heap) > 1:
        n1, i1, _ = heapq.heappop(heap)
        n2, i2, _ = heapq.heappop(heap)
        for ch in groups[i1]: codes[ch] = "0" + codes[ch]
        for ch in groups[i2]: codes[ch] = "1" + codes[ch]
        groups[next_id] = groups.pop(i1) + groups.pop(i2)
        heapq.heappush(heap, (n1 + n2, next_id, ""))
        next_id += 1
    return codes

text = "abracadabra"
codes = huffman(text)
for ch in sorted(codes, key=lambda c: (len(codes[c]), c)):
    print(ch, text.count(ch), codes[ch])
bits = sum(len(codes[c]) for c in text)
print(f"{bits} bits instead of {8 * len(text)}")
```

```output
a 5 0
b 2 110
c 1 100
d 1 101
r 2 111
23 bits instead of 88
```

## Minimum spanning tree

Connect all vertices with the least total edge weight (cheapest cable network). **Kruskal's algorithm** greedily adds the cheapest edge that does not create a cycle, tracked with a *union-find* structure:

```python run
edges = [(7, "A", "B"), (5, "A", "D"), (8, "B", "C"), (9, "B", "D"), (7, "B", "E"),
         (5, "C", "E"), (15, "D", "E"), (6, "D", "F"), (8, "E", "F"), (9, "E", "G"), (11, "F", "G")]

parent = {}
def find(x):
    parent.setdefault(x, x)
    while parent[x] != x:
        parent[x] = parent[parent[x]]   # path compression
        x = parent[x]
    return x

tree, total = [], 0
for w, u, v in sorted(edges):
    ru, rv = find(u), find(v)
    if ru != rv:                        # different groups: no cycle
        parent[ru] = rv
        tree.append(f"{u}{v}")
        total += w
print(tree, "total", total)
```

```output
['AD', 'CE', 'DF', 'AB', 'BE', 'EG'] total 39
```

## Greedy or dynamic programming?

| | Greedy | Dynamic programming |
|---|---|---|
| choices | one, never undone | considers all, keeps the best |
| speed | usually faster | slower, more memory |
| correctness | only for some problems | general when subproblems overlap |

A good habit: try to find a small counter-example to a greedy rule before trusting it.

```quiz
? Which rule solves activity selection optimally?
* Always choose the meeting that ends first
- Always choose the shortest meeting
- Always choose the meeting that starts first

? Is "largest coin first" always optimal?
- Yes, for every coin system
* No, only for some coin systems
- Never

? What does Kruskal's algorithm check before adding an edge?
* That it does not create a cycle
- That it is the longest edge
- That both vertices are leaves
```
