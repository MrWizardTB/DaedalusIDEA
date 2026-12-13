# Binary Search Trees

A **binary search tree** (BST) keeps a simple rule at every node: everything in the **left** subtree is smaller, everything in the **right** subtree is larger. Searching follows one path from the root, so it takes O(height) steps.

![Search goes left for smaller and right for larger values](images/bst.svg)

```python run
class Node:
    def __init__(self, key):
        self.key, self.left, self.right = key, None, None

def insert(root, key):
    if root is None:
        return Node(key)
    if key < root.key:
        root.left = insert(root.left, key)
    elif key > root.key:
        root.right = insert(root.right, key)
    return root

def search(root, key, path=()):
    if root is None:
        return None, path
    path += (root.key,)
    if key == root.key:
        return root, path
    return search(root.left if key < root.key else root.right, key, path)

def inorder(n):
    return inorder(n.left) + [n.key] + inorder(n.right) if n else []

root = None
for k in [50, 30, 70, 20, 40, 60, 80, 35]:
    root = insert(root, k)

print(inorder(root))                       # always sorted
node, path = search(root, 35)
print("found 35 via", path)
node, path = search(root, 65)
print("65 missing; checked", path)
```

```output
[20, 30, 35, 40, 50, 60, 70, 80]
found 35 via (50, 30, 40, 35)
65 missing; checked (50, 70, 60)
```

An in-order traversal of a BST lists the keys in sorted order.

## Balance matters

The height depends on the insertion order. Inserting sorted data produces a tree that is really a linked list, and search becomes O(n):

```python run
import random

class Node:
    def __init__(self, key):
        self.key, self.left, self.right = key, None, None

def insert(root, key):
    if root is None:
        return Node(key)
    if key < root.key:
        root.left = insert(root.left, key)
    else:
        root.right = insert(root.right, key)
    return root

def height(n):
    return 0 if n is None else 1 + max(height(n.left), height(n.right))

keys = list(range(500))
sorted_tree = None
for k in keys:
    sorted_tree = insert(sorted_tree, k)

random.seed(7)
random.shuffle(keys)
random_tree = None
for k in keys:
    random_tree = insert(random_tree, k)

print("height after sorted inserts:", height(sorted_tree))
print("height after random inserts:", height(random_tree) < 30)
```

```output
height after sorted inserts: 500
height after random inserts: True
```

**Self-balancing** trees (AVL trees, red-black trees, B-trees) rotate nodes during inserts and deletes to keep the height O(log n). Databases index tables with B-trees; Java's `TreeMap` and C++'s `std::map` are red-black trees.

## Deleting

Deleting a node with two children replaces its key with its **in-order successor** (the smallest key in its right subtree):

```python run
class Node:
    def __init__(self, key):
        self.key, self.left, self.right = key, None, None

def insert(root, key):
    if root is None: return Node(key)
    if key < root.key: root.left = insert(root.left, key)
    else: root.right = insert(root.right, key)
    return root

def delete(root, key):
    if root is None:
        return None
    if key < root.key:
        root.left = delete(root.left, key)
    elif key > root.key:
        root.right = delete(root.right, key)
    else:
        if root.left is None: return root.right
        if root.right is None: return root.left
        succ = root.right
        while succ.left:
            succ = succ.left
        root.key = succ.key
        root.right = delete(root.right, succ.key)
    return root

def inorder(n): return inorder(n.left) + [n.key] + inorder(n.right) if n else []

root = None
for k in [50, 30, 70, 20, 40, 60, 80]:
    root = insert(root, k)
root = delete(root, 50)
print(root.key, inorder(root))
```

```output
60 [20, 30, 40, 60, 70, 80]
```

```quiz
? In a BST, where are keys smaller than a node?
* In its left subtree
- In its right subtree
- Anywhere

? What does an in-order traversal of a BST produce?
* The keys in sorted order
- The keys in insertion order
- The keys level by level

? Why do self-balancing trees exist?
* To keep the height O(log n) whatever the insertion order
- To store duplicates
- To make trees use less memory
```
