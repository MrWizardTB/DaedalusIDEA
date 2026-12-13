# Dynamic Programming

**Dynamic programming** (DP) solves a problem by combining the answers to smaller, **overlapping** subproblems, computing each one only once. It applies when:

1. the best answer is built from best answers to subproblems, and
2. the same subproblems come up again and again.

There are two styles: **top-down** (recursion plus memoisation) and **bottom-up** (fill a table from the smallest cases).

## Climbing stairs

How many ways are there to climb *n* stairs taking 1 or 2 steps at a time? The last move was either 1 step (from *n−1*) or 2 steps (from *n−2*), so `ways(n) = ways(n-1) + ways(n-2)`.

```python run
from functools import cache

@cache
def ways_top_down(n):
    return 1 if n <= 1 else ways_top_down(n - 1) + ways_top_down(n - 2)

def ways_bottom_up(n):
    table = [1, 1] + [0] * (n - 1)
    for i in range(2, n + 1):
        table[i] = table[i - 1] + table[i - 2]
    return table[n]

print([ways_top_down(n) for n in range(1, 11)])
print(ways_bottom_up(50))
```

```output
[1, 2, 3, 5, 8, 13, 21, 34, 55, 89]
20365011074
```

## Coin change

What is the fewest coins that make an amount? Greedy (always take the biggest coin) fails for some coin systems; DP is always right:

```python run
def min_coins(coins, amount):
    INF = float("inf")
    best = [0] + [INF] * amount           # best[a] = fewest coins for amount a
    for a in range(1, amount + 1):
        for c in coins:
            if c <= a and best[a - c] + 1 < best[a]:
                best[a] = best[a - c] + 1
    return best[amount] if best[amount] < INF else None

def greedy_coins(coins, amount):
    count = 0
    for c in sorted(coins, reverse=True):
        count += amount // c
        amount %= c
    return count if amount == 0 else None

print(min_coins([1, 3, 4], 6), greedy_coins([1, 3, 4], 6))   # 3+3 beats 4+1+1
print(min_coins([1, 5, 10, 25], 63))
print(min_coins([5, 10], 3))
```

```output
2 3
6
None
```

![The DP table: each cell is built from cells already filled](images/dp-table.svg)

## Longest common subsequence

The longest sequence of characters that appears, in order, in both strings, the basis of `diff` tools:

```python run
def lcs(a, b):
    rows, cols = len(a) + 1, len(b) + 1
    t = [[0] * cols for _ in range(rows)]
    for i in range(1, rows):
        for j in range(1, cols):
            if a[i - 1] == b[j - 1]:
                t[i][j] = t[i - 1][j - 1] + 1
            else:
                t[i][j] = max(t[i - 1][j], t[i][j - 1])
    # walk back through the table to recover the sequence
    out, i, j = [], len(a), len(b)
    while i and j:
        if a[i - 1] == b[j - 1]:
            out.append(a[i - 1]); i -= 1; j -= 1
        elif t[i - 1][j] >= t[i][j - 1]:
            i -= 1
        else:
            j -= 1
    return "".join(reversed(out))

print(lcs("ABCBDAB", "BDCABA"))
print(lcs("labyrinth", "library"))
```

```output
BCBA
lay
```

## 0/1 knapsack

Choose items with the greatest total value that fit in a bag of limited capacity:

```python run
def knapsack(items, capacity):
    best = [0] * (capacity + 1)                     # best[w] = best value with weight ≤ w
    for name, weight, value in items:
        for w in range(capacity, weight - 1, -1):   # backwards: each item used once
            best[w] = max(best[w], best[w - weight] + value)
    return best[capacity]

items = [("map", 1, 15), ("rope", 3, 20), ("lamp", 4, 30), ("food", 2, 25)]
print(knapsack(items, 5))
print(knapsack(items, 10))
```

```output
45
90
```

## How to find a DP solution

1. Define the subproblem in words: "best[a] = the fewest coins for amount a".
2. Write the recurrence: how one answer follows from smaller ones.
3. Identify base cases.
4. Choose an order that computes smaller subproblems first, or memoise.

```quiz
? When does dynamic programming help?
* When subproblems overlap and combine into the answer
- When the input is sorted
- Only for problems about money

? Why does greedy fail for coins [1, 3, 4] and amount 6?
* Taking 4 first leads to 4+1+1, but 3+3 uses fewer coins
- Greedy cannot handle the coin 1
- 6 cannot be made from those coins

? What does memoisation do?
* Stores results so each subproblem is computed once
- Sorts the input
- Removes recursion limits
```
