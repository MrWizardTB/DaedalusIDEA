# Graphs, BFS and DFS

A **graph** is a set of **vertices** (nodes) connected by **edges**. Edges can be **directed** (one-way, like links between web pages) or **undirected** (two-way, like friendships), and can carry **weights** (distances, costs). Road maps, networks, dependencies and social networks are graphs.

## Representing a graph

An **adjacency list** maps each vertex to its neighbours: compact and fast to iterate.

```python run
from collections import defaultdict

edges = [("A", "B"), ("A", "C"), ("B", "D"), ("C", "D"), ("D", "E"), ("F", "G")]
graph = defaultdict(list)
for u, v in edges:                 # undirected: add both directions
    graph[u].append(v)
    graph[v].append(u)

for vertex in sorted(graph):
    print(vertex, "→", graph[vertex])
```

```output
A → ['B', 'C']
B → ['A', 'D']
C → ['A', 'D']
D → ['B', 'C', 'E']
E → ['D']
F → ['G']
G → ['F']
```

## Breadth-first search

**BFS** explores in rings: first the neighbours, then their neighbours. With a queue, it finds the **shortest path** (fewest edges) in an unweighted graph.

![BFS spreads in rings from the start; DFS follows one path as deep as it can](images/bfs-dfs.svg)

```python run
from collections import deque

graph = {"A": ["B", "C"], "B": ["A", "D"], "C": ["A", "D"], "D": ["B", "C", "E"], "E": ["D"]}

def bfs_path(graph, start, goal):
    previous = {start: None}
    queue = deque([start])
    while queue:
        node = queue.popleft()
        if node == goal:
            path = []
            while node is not None:
                path.append(node)
                node = previous[node]
            return path[::-1]
        for nxt in graph[node]:
            if nxt not in previous:
                previous[nxt] = node
                queue.append(nxt)
    return None

print(bfs_path(graph, "A", "E"))
```

```output
['A', 'B', 'D', 'E']
```

## Depth-first search

**DFS** follows one path as far as it can, then backtracks. Recursion (or an explicit stack) does the job:

```python run
graph = {"A": ["B", "C"], "B": ["D"], "C": ["D", "E"], "D": ["F"], "E": ["F"], "F": []}

def dfs(node, seen=None, order=None):
    if seen is None:
        seen, order = set(), []
    seen.add(node)
    order.append(node)
    for nxt in graph[node]:
        if nxt not in seen:
            dfs(nxt, seen, order)
    return order

print(dfs("A"))
```

```output
['A', 'B', 'D', 'F', 'C', 'E']
```

## Topological sort

For a directed graph without cycles, a **topological order** lists every vertex before the ones that depend on it: the order to build modules, take courses or run tasks.

```python run
from collections import deque

deps = {"app": ["ui", "core"], "ui": ["core"], "core": ["lang"], "lang": [], "tests": ["app"]}
# reverse the edges: lang must come before core, etc.
needed_by = {k: [] for k in deps}
indegree = {k: len(v) for k, v in deps.items()}
for module, requires in deps.items():
    for r in requires:
        needed_by[r].append(module)

queue = deque(sorted(k for k, d in indegree.items() if d == 0))
order = []
while queue:
    m = queue.popleft()
    order.append(m)
    for nxt in needed_by[m]:
        indegree[nxt] -= 1
        if indegree[nxt] == 0:
            queue.append(nxt)
print(" → ".join(order))
```

```output
lang → core → ui → app → tests
```

If some vertices are never reached, the graph has a cycle and no valid order exists.

## Counting connected groups

```python run
grid = ["11000",
        "11010",
        "00011",
        "00000",
        "10001"]

def islands(grid):
    seen = set()
    def sink(r, c):
        if (r, c) in seen or not (0 <= r < len(grid) and 0 <= c < len(grid[0])) or grid[r][c] == "0":
            return
        seen.add((r, c))
        for dr, dc in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            sink(r + dr, c + dc)
    count = 0
    for r in range(len(grid)):
        for c in range(len(grid[0])):
            if grid[r][c] == "1" and (r, c) not in seen:
                count += 1
                sink(r, c)
    return count

print(islands(grid), "islands")
```

```output
4 islands
```

BFS and DFS both run in O(V + E): every vertex and edge is handled once.

```quiz
? Which search finds the path with the fewest edges in an unweighted graph?
* Breadth-first search
- Depth-first search
- Both always give the same path

? What does a topological sort produce?
* An order where each item comes before the items that depend on it
- The shortest path
- The vertices sorted alphabetically

? What is the complexity of BFS?
- O(V × E)
* O(V + E)
- O(log V)
```
