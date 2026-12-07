# Loops: for and while

Loops repeat a block of code. Python has two: `for` goes through the items of a collection, and `while` repeats as long as a condition is true.

## The for loop

```python run
fruits = ["apple", "banana", "cherry"]
for fruit in fruits:
    print("I like", fruit)
```

```output
I like apple
I like banana
I like cherry
```

A `for` loop works on any *iterable*: lists, strings, dictionaries, files and more.

```python run
for letter in "abc":
    print(letter.upper())
```

```output
A
B
C
```

## range()

`range()` produces a sequence of numbers, which is how you loop a fixed number of times. `range(stop)` counts from 0; `range(start, stop, step)` gives more control. The stop value is never included.

```python run
print(list(range(5)))
print(list(range(2, 10, 3)))
print(list(range(5, 0, -1)))

for i in range(3):
    print("lap", i + 1)
```

```output
[0, 1, 2, 3, 4]
[2, 5, 8]
[5, 4, 3, 2, 1]
lap 1
lap 2
lap 3
```

## enumerate() and zip()

`enumerate()` gives the position along with each item, and `zip()` walks several sequences side by side:

```python run
names = ["Ada", "Linus", "Grace"]
langs = ["Analytical Engine", "C", "COBOL"]

for i, name in enumerate(names, start=1):
    print(i, name)

for name, lang in zip(names, langs):
    print(f"{name}: {lang}")
```

```output
1 Ada
2 Linus
3 Grace
Ada: Analytical Engine
Linus: C
Grace: COBOL
```

## The while loop

`while` checks its condition before every round:

```python run
countdown = 3
while countdown > 0:
    print(countdown)
    countdown -= 1
print("Lift-off!")
```

```output
3
2
1
Lift-off!
```

Make sure something inside the loop eventually makes the condition false, or the loop runs forever. Stop a runaway program with the Stop button (Ctrl+F2).

## break and continue

`break` leaves the loop at once; `continue` skips to the next round.

```python run
for n in range(1, 10):
    if n % 2 == 0:
        continue
    if n > 7:
        break
    print(n)
```

```output
1
3
5
7
```

## else on a loop

A loop's `else` block runs when the loop finishes **without** `break`, which is handy for searches:

```python run
def find(items, target):
    for i, item in enumerate(items):
        if item == target:
            print("found at", i)
            break
    else:
        print("not found")

find([4, 8, 15], 8)
find([4, 8, 15], 16)
```

```output
found at 1
not found
```

## Nested loops

```python run
for row in range(1, 4):
    print(" ".join(str(row * col).rjust(2) for col in range(1, 6)))
```

```output
 1  2  3  4  5
 2  4  6  8 10
 3  6  9 12 15
```

```quiz
? How many numbers does `range(2, 8)` produce?
- 8
* 6
- 7
> 2, 3, 4, 5, 6 and 7: the stop value is not included.

? What does `continue` do?
- Ends the loop
* Skips the rest of this round and starts the next one
- Restarts the loop from the beginning

? When does a `for` loop's `else` block run?
* When the loop ends without `break`
- When the loop body raises an error
- Only when the loop runs zero times
```
