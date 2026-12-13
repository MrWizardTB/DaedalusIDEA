# Trees and Traversal

A **tree** is a hierarchy of nodes: one **root**, and every other node has exactly one **parent**. Nodes without children are **leaves**. File systems, HTML documents, organisation charts and parsed source code are all trees.

![A binary tree and the order each traversal visits it](images/tree.svg)

In a **binary tree**, each node has at most two children: left and right.

```python run
class Node:
    def __init__(self, value, left=None, right=None):
        self.value, self.left, self.right = value, left, right

#        F
#      /   \
#     B     G
#    / \     \
#   A   D     I
#      / \   /
#     C   E H
tree = Node("F",
            Node("B", Node("A"), Node("D", Node("C"), Node("E"))),
            Node("G", None, Node("I", Node("H"))))

def preorder(n):  return [n.value] + preorder(n.left) + preorder(n.right) if n else []
def inorder(n):   return inorder(n.left) + [n.value] + inorder(n.right) if n else []
def postorder(n): return postorder(n.left) + postorder(n.right) + [n.value] if n else []

print("pre: ", " ".join(preorder(tree)))
print("in:  ", " ".join(inorder(tree)))
print("post:", " ".join(postorder(tree)))
```

```output
pre:  F B A D C E G I H
in:   A B C D E F G H I
post: A C E D B H I G F
```

| Traversal | Order | Typical use |
|---|---|---|
| pre-order | node, left, right | copying a tree, printing an outline |
| in-order | left, node, right | a binary search tree in sorted order |
| post-order | left, right, node | deleting a tree, evaluating expressions |
| level-order | level by level | shortest paths, printing by depth |

## Level-order traversal

Level order uses a **queue** instead of recursion:

```python run
from collections import deque

class Node:
    def __init__(self, value, left=None, right=None):
        self.value, self.left, self.right = value, left, right

tree = Node(1, Node(2, Node(4), Node(5)), Node(3, None, Node(6)))

def levels(root):
    result, queue = [], deque([root])
    while queue:
        level = []
        for _ in range(len(queue)):
            node = queue.popleft()
            level.append(node.value)
            queue.extend(c for c in (node.left, node.right) if c)
        result.append(level)
    return result

print(levels(tree))
```

```output
[[1], [2, 3], [4, 5, 6]]
```

## Height and size

Most tree questions have short recursive answers:

```python run
class Node:
    def __init__(self, value, left=None, right=None):
        self.value, self.left, self.right = value, left, right

tree = Node(1, Node(2, Node(4), Node(5, Node(7))), Node(3, None, Node(6)))

def size(n):   return 0 if n is None else 1 + size(n.left) + size(n.right)
def height(n): return 0 if n is None else 1 + max(height(n.left), height(n.right))
def leaves(n):
    if n is None: return []
    if not n.left and not n.right: return [n.value]
    return leaves(n.left) + leaves(n.right)

print(size(tree), height(tree), leaves(tree))
```

```output
7 4 [4, 7, 6]
```

## Trees with many children

Not every tree is binary. A folder tree has any number of children per node:

```python run
tree = {"src": {"main.py": None, "util": {"io.py": None, "text.py": None}}, "README.md": None}

def show(node, indent=""):
    for i, (name, child) in enumerate(sorted(node.items())):
        last = i == len(node) - 1
        print(indent + ("└── " if last else "├── ") + name)
        if child:
            show(child, indent + ("    " if last else "│   "))

show(tree)
```

```output
├── README.md
└── src
    ├── main.py
    └── util
        ├── io.py
        └── text.py
```

```quiz
? Which traversal visits a node before its children?
* Pre-order
- In-order
- Post-order

? Which structure does level-order traversal use?
- A stack
* A queue
- A hash table

? What is a leaf?
* A node with no children
- The root node
- A node with exactly one child
```
