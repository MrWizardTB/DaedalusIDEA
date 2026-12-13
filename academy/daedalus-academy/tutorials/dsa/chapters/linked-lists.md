# Linked Lists

A **linked list** is a chain of nodes. Each node holds a value and a reference to the next node. Nodes can live anywhere in memory, so inserting or removing at a known position is O(1), but reaching position *i* means walking *i* links: O(n).

![Each node points to the next; the last points to None](images/linked-list.svg)

```python run
class Node:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next

class LinkedList:
    def __init__(self):
        self.head = None
        self.size = 0

    def push_front(self, value):          # O(1)
        self.head = Node(value, self.head)
        self.size += 1

    def __iter__(self):
        node = self.head
        while node:
            yield node.value
            node = node.next

    def __repr__(self):
        return " -> ".join(map(str, self)) + " -> None"

lst = LinkedList()
for x in [3, 2, 1]:
    lst.push_front(x)
print(lst, f"(size {lst.size})")
```

```output
1 -> 2 -> 3 -> None (size 3)
```

## Inserting and deleting

```python run
class Node:
    def __init__(self, value, next=None):
        self.value, self.next = value, next

def show(head):
    out = []
    while head:
        out.append(str(head.value))
        head = head.next
    return " -> ".join(out)

def insert_after(node, value):            # O(1) once you have the node
    node.next = Node(value, node.next)

def delete(head, value):                  # O(n): we must find it first
    if head and head.value == value:
        return head.next
    prev = head
    while prev and prev.next:
        if prev.next.value == value:
            prev.next = prev.next.next    # unlink: skip over the node
            break
        prev = prev.next
    return head

head = Node(1, Node(2, Node(4)))
insert_after(head.next, 3)
print(show(head))
head = delete(head, 2)
print(show(head))
head = delete(head, 1)
print(show(head))
```

```output
1 -> 2 -> 3 -> 4
1 -> 3 -> 4
3 -> 4
```

## Reversing a list

A classic exercise: reverse the links in place with three pointers.

```python run
class Node:
    def __init__(self, value, next=None):
        self.value, self.next = value, next

def from_list(values):
    head = None
    for v in reversed(values):
        head = Node(v, head)
    return head

def to_list(head):
    out = []
    while head:
        out.append(head.value)
        head = head.next
    return out

def reverse(head):
    prev = None
    while head:
        head.next, prev, head = prev, head, head.next
    return prev

print(to_list(reverse(from_list([1, 2, 3, 4, 5]))))
```

```output
[5, 4, 3, 2, 1]
```

## Arrays or linked lists?

| | Dynamic array | Linked list |
|---|---|---|
| access by index | O(1) | O(n) |
| insert/delete at front | O(n) | O(1) |
| insert/delete at a known node | O(n) | O(1) |
| memory | compact, cache-friendly | one extra reference per node |

In practice, arrays win most of the time because modern CPUs read neighbouring memory very fast. Linked lists matter inside other structures (hash table buckets, LRU caches, `collections.deque` uses linked blocks).

```quiz
? What is the cost of reading the i-th element of a linked list?
- O(1)
* O(n)
- O(log n)

? How do you delete a node from a singly linked list?
* Point the previous node's next past it
- Set its value to None
- Move every later node back by one

? Why are arrays often faster than linked lists in practice?
* Their elements sit next to each other, which CPUs read quickly
- They use less code
- Linked lists cannot be sorted
```
