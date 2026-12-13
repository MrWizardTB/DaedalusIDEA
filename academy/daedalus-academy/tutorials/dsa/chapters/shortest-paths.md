# Shortest Paths

When edges have **weights** (distances, travel times, costs), the path with the fewest edges is not necessarily the cheapest. **Dijkstra's algorithm** finds the cheapest paths from one start vertex, as long as no weight is negative.

![Dijkstra settles the closest unsettled vertex each step](images/dijkstra.svg)

## Dijkstra's algorithm

Keep a priority queue of (distance, vertex). Repeatedly take the closest vertex not yet settled, then try to improve its neighbours' distances through it.

```python run
import heapq

roads = {
    "A": {"B": 4, "C": 2},
    "B": {"C": 5, "D": 10},
    "C": {"E": 3},
    "D": {"F": 11},
    "E": {"D": 4},
    "F": {},
}

def dijkstra(graph, start):
    dist = {start: 0}
    previous = {}
    heap = [(0, start)]
    settled = set()
    while heap:
        d, node = heapq.heappop(heap)
        if node in settled:
            continue
        settled.add(node)
        for nxt, w in graph[node].items():
            nd = d + w
            if nd < dist.get(nxt, float("inf")):
                dist[nxt] = nd
                previous[nxt] = node
                heapq.heappush(heap, (nd, nxt))
    return dist, previous

def path_to(previous, goal):
    path = [goal]
    while path[-1] in previous:
        path.append(previous[path[-1]])
    return path[::-1]

dist, prev = dijkstra(roads, "A")
print(dict(sorted(dist.items())))
print(" → ".join(path_to(prev, "F")), "costs", dist["F"])
```

```output
{'A': 0, 'B': 4, 'C': 2, 'D': 9, 'E': 5, 'F': 20}
A → C → E → D → F costs 20
```

The direct-looking route A → B → D costs 14, but A → C → E → D costs only 9.

With a binary heap, Dijkstra runs in O((V + E) log V).

## Grids

Many puzzles and games are grids where each cell costs something to enter:

```python run
import heapq

terrain = [
    [1, 1, 5, 1],
    [1, 9, 5, 1],
    [1, 1, 1, 1],
]

def cheapest(grid):
    rows, cols = len(grid), len(grid[0])
    best = {(0, 0): grid[0][0]}
    heap = [(grid[0][0], 0, 0)]
    while heap:
        cost, r, c = heapq.heappop(heap)
        if (r, c) == (rows - 1, cols - 1):
            return cost
        if cost > best[(r, c)]:
            continue
        for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            nr, nc = r + dr, c + dc
            if 0 <= nr < rows and 0 <= nc < cols:
                nd = cost + grid[nr][nc]
                if nd < best.get((nr, nc), float("inf")):
                    best[(nr, nc)] = nd
                    heapq.heappush(heap, (nd, nr, nc))

print(cheapest(terrain))
```

```output
6
```

## Other algorithms

| Algorithm | Use |
|---|---|
| BFS | unweighted graphs: O(V + E) |
| Dijkstra | non-negative weights: O((V + E) log V) |
| Bellman-Ford | negative weights allowed, detects negative cycles: O(V·E) |
| A* | Dijkstra guided by an estimate of the remaining distance; used in games and maps |
| Floyd-Warshall | all pairs at once: O(V³) |

```quiz
? When can Dijkstra's algorithm give wrong answers?
* When some edge weights are negative
- When the graph has cycles
- When there are more than 100 vertices

? Which data structure makes Dijkstra efficient?
- A stack
* A priority queue (heap)
- A linked list

? What does A* add to Dijkstra?
* An estimate of the remaining distance to guide the search
- Support for negative weights
- Parallel processing
```
