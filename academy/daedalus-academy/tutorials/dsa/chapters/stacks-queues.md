# Stacks and Queues

## Stack: last in, first out

A **stack** only adds and removes at the top, like a pile of plates. A Python list is a perfect stack: `append` pushes and `pop` removes the last item, both O(1).

![Stack: push and pop at the top. Queue: enqueue at the back, dequeue at the front](images/stack-queue.svg)

```python run
stack = []
for page in ["home", "products", "cart"]:
    stack.append(page)                 # visit a page
print("current:", stack[-1])
stack.pop()                            # press "back"
print("back to:", stack[-1])
print("history:", stack)
```

```output
current: cart
back to: products
history: ['home', 'products']
```

Stacks are everywhere: the call stack, undo, "back" in a browser, and parsing nested structures.

## Balanced brackets

```python run
def balanced(text):
    pairs = {")": "(", "]": "[", "}": "{"}
    stack = []
    for ch in text:
        if ch in "([{":
            stack.append(ch)
        elif ch in pairs:
            if not stack or stack.pop() != pairs[ch]:
                return False
    return not stack

for s in ["(a[1] + {b})", "(]", "((x)", "f(g[h{}])"]:
    print(f"{s:14} {balanced(s)}")
```

```output
(a[1] + {b})   True
(]             False
((x)           False
f(g[h{}])      True
```

## Queue: first in, first out

A **queue** adds at the back and removes from the front, like a line at a counter. Use `collections.deque`: both ends are O(1), unlike `list.pop(0)`, which is O(n).

```python run
from collections import deque

queue = deque()
for job in ["print report", "send email", "backup"]:
    queue.append(job)                  # enqueue
while queue:
    print("doing:", queue.popleft())   # dequeue
```

```output
doing: print report
doing: send email
doing: backup
```

Queues hold work waiting to be processed: print jobs, web requests, messages between services, and the frontier of a breadth-first search.

## Evaluating postfix expressions

In postfix notation (`3 4 + 2 *`), operators come after their operands. A stack evaluates it in one pass:

```python run
def eval_postfix(expr):
    stack = []
    ops = {"+": lambda a, b: a + b, "-": lambda a, b: a - b,
           "*": lambda a, b: a * b, "/": lambda a, b: a / b}
    for token in expr.split():
        if token in ops:
            b, a = stack.pop(), stack.pop()
            stack.append(ops[token](a, b))
        else:
            stack.append(float(token))
    return stack.pop()

print(eval_postfix("3 4 + 2 *"))       # (3 + 4) * 2
print(eval_postfix("5 1 2 + 4 * + 3 -"))
```

```output
14.0
14.0
```

```quiz
? Which order does a stack use?
* Last in, first out
- First in, first out
- Sorted order

? Why use deque instead of list for a queue?
* popleft is O(1); list.pop(0) is O(n)
- deque uses less memory for small queues
- list cannot hold strings

? Which structure fits an undo feature?
* A stack
- A queue
- A hash table
```
