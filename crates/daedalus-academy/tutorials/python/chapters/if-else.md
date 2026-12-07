# Conditions: if, elif, else

Programs need to make decisions. The `if` statement runs a block only when a condition is true.

```python run
temperature = 31

if temperature > 30:
    print("It's hot. Drink water.")
```

```output
It's hot. Drink water.
```

## else

`else` runs when the condition is false:

```python run
balance = 40
price = 55

if balance >= price:
    print("Purchase complete.")
else:
    print(f"You need {price - balance} more.")
```

```output
You need 15 more.
```

## elif

`elif` ("else if") checks further conditions in order. Only the **first** true branch runs.

```python run
def grade(score):
    if score >= 90:
        return "A"
    elif score >= 80:
        return "B"
    elif score >= 70:
        return "C"
    else:
        return "F"

for s in [95, 85, 72, 40]:
    print(s, grade(s))
```

```output
95 A
85 B
72 C
40 F
```

## Combining conditions

Use `and`, `or` and `not`, and nest `if` statements when a decision has several steps:

```python run
age = 25
has_ticket = True

if age >= 18 and has_ticket:
    print("Welcome to the concert.")

if not has_ticket:
    print("Please buy a ticket.")
```

```output
Welcome to the concert.
```

## The conditional expression

For a simple choice between two values there is a one-line form, `a if condition else b`:

```python run
n = 7
kind = "even" if n % 2 == 0 else "odd"
print(n, "is", kind)
```

```output
7 is odd
```

## match (Python 3.10+)

`match` compares a value against several *patterns*, which reads well when there are many cases:

```python run
def describe(command):
    match command.split():
        case ["go", direction]:
            return f"You walk {direction}."
        case ["look"]:
            return "You see a dark corridor."
        case ["quit" | "exit"]:
            return "Goodbye!"
        case _:
            return "I don't understand."

print(describe("go north"))
print(describe("look"))
print(describe("exit"))
print(describe("dance"))
```

```output
You walk north.
You see a dark corridor.
Goodbye!
I don't understand.
```

The `_` pattern matches anything, like `else`.

## pass

A block cannot be empty. Use `pass` as a placeholder that does nothing:

```python
if user_is_admin:
    pass  # TODO: show the admin menu
```

```quiz
? With `x = 85`, how many branches of an `if / elif / elif / else` chain can run?
* Exactly one
- Every branch whose condition is true
- None, if there is an else

? What does `"yes" if 0 else "no"` give?
- "yes"
* "no"
> `0` is falsy, so the value after `else` is used.

? Which keyword is an empty placeholder statement?
- skip
- continue
* pass
```
