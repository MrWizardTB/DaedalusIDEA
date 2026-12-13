# Recursion

A **recursive** function calls itself on a smaller version of the problem. It needs:

1. a **base case** that is answered directly, and
2. a **recursive case** that moves toward the base case.

```python run
def factorial(n):
    if n <= 1:              # base case
        return 1
    return n * factorial(n - 1)

print(factorial(5))
print([factorial(n) for n in range(8)])
```

```output
120
[1, 1, 2, 6, 24, 120, 720, 5040]
```

![Each call waits on the stack until the smaller call returns](images/call-stack.svg)

Each call gets its own frame on the **call stack**. `factorial(5)` waits for `factorial(4)`, which waits for `factorial(3)`… until the base case returns and the results multiply back up.

## Recursion on structures

Recursion shines on things that contain smaller versions of themselves: folders, nested lists, trees.

```python run
def flatten(items):
    result = []
    for x in items:
        if isinstance(x, list):
            result.extend(flatten(x))      # a smaller problem of the same kind
        else:
            result.append(x)
    return result

def depth(items):
    if not isinstance(items, list):
        return 0
    return 1 + max((depth(x) for x in items), default=0)

nested = [1, [2, [3, 4], 5], [[6]], 7]
print(flatten(nested))
print("depth:", depth(nested))
```

```output
[1, 2, 3, 4, 5, 6, 7]
depth: 3
```

## The cost of repeated work

The naive Fibonacci function calls itself twice, recomputing the same values again and again: O(2ⁿ).

```python run
from functools import cache

calls = 0
def fib_naive(n):
    global calls
    calls += 1
    return n if n < 2 else fib_naive(n - 1) + fib_naive(n - 2)

@cache
def fib_memo(n):
    return n if n < 2 else fib_memo(n - 1) + fib_memo(n - 2)

print(fib_naive(25), f"({calls} calls)")
print(fib_memo(25), f"({fib_memo.cache_info().misses} distinct calls)")
print(fib_memo(200))
```

```output
75025 (242785 calls)
75025 (26 distinct calls)
280571172992510140037611932413038677189525
```

**Memoisation** (remembering results) turns it into O(n). This idea is the basis of dynamic programming.

## Recursion limits

Python allows about 1000 nested calls by default. Deep recursion raises `RecursionError`; rewrite such functions as loops:

```python run
import sys

def count_down(n):
    return 0 if n == 0 else count_down(n - 1)

print(sys.getrecursionlimit() >= 1000)
try:
    count_down(100_000)
except RecursionError:
    print("RecursionError: too deep")

def count_down_loop(n):
    while n > 0:
        n -= 1
    return n
print(count_down_loop(100_000))
```

```output
True
RecursionError: too deep
0
```

## Towers of Hanoi

```python run
def hanoi(n, source, target, spare, moves):
    if n == 0:
        return
    hanoi(n - 1, source, spare, target, moves)   # move n-1 out of the way
    moves.append((source, target))               # move the biggest disc
    hanoi(n - 1, spare, target, source, moves)   # put n-1 back on top

moves = []
hanoi(3, "A", "C", "B", moves)
print(len(moves), "moves:", " ".join(f"{a}→{b}" for a, b in moves))
```

```output
7 moves: A→C A→B C→B A→C B→A B→C A→C
```

```quiz
? What does every recursive function need?
* A base case that stops the recursion
- A global variable
- A loop

? Why is naive recursive Fibonacci slow?
* It recomputes the same values many times
- Recursion is always slow in Python
- It uses floating-point numbers

? What happens if recursion goes about 1000 levels deep in Python?
* A RecursionError is raised
- It switches to a loop automatically
- The answer is rounded
```
