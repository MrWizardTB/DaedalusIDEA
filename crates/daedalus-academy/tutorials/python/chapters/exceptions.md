# Exceptions

When something goes wrong while a program runs, such as dividing by zero, opening a missing file or converting `"abc"` to a number, Python raises an *exception*. If nothing handles it, the program stops and prints a *traceback* that shows where the error happened.

```python run
numbers = [1, 2, 3]
print(numbers[10])
```

Running this ends with:

```text
Traceback (most recent call last):
  File "main.py", line 2, in <module>
    print(numbers[10])
IndexError: list index out of range
```

Read a traceback from the bottom: the last line names the exception and the message, and the lines above show where it happened.

## try and except

Put code that might fail in a `try` block, and handle the failure in `except`:

```python run
def to_number(text):
    try:
        return int(text)
    except ValueError:
        print(f"{text!r} is not a whole number")
        return None

print(to_number("42"))
print(to_number("forty-two"))
```

```output
42
'forty-two' is not a whole number
None
```

Always catch the **specific** exception you expect. A bare `except:` also hides typos and real bugs.

## Several exceptions, else and finally

```python run
def divide(a, b):
    try:
        result = a / b
    except ZeroDivisionError:
        print("cannot divide by zero")
    except TypeError as error:
        print("bad types:", error)
    else:
        print("result:", result)
    finally:
        print("done")

divide(10, 4)
divide(1, 0)
divide("x", 2)
```

```output
result: 2.5
done
cannot divide by zero
done
bad types: unsupported operand type(s) for /: 'str' and 'int'
done
```

- `else` runs only if no exception happened.
- `finally` runs **always**, which makes it the place for clean-up.

## Common exceptions

| Exception | Raised when |
|---|---|
| `ValueError` | A value has the right type but a bad content, like `int("x")` |
| `TypeError` | An operation gets the wrong type, like `"a" + 1` |
| `KeyError` | A dictionary key is missing |
| `IndexError` | A list position is out of range |
| `FileNotFoundError` | A file does not exist |
| `ZeroDivisionError` | Division by zero |
| `AttributeError` | An object has no such attribute or method |

## Raising exceptions

Use `raise` to signal an error in your own code:

```python run
def set_age(age):
    if age < 0:
        raise ValueError(f"age cannot be negative: {age}")
    return age

try:
    set_age(-5)
except ValueError as error:
    print("Error:", error)
```

```output
Error: age cannot be negative: -5
```

## Custom exceptions

Define your own exception by subclassing `Exception`:

```python run
class InsufficientFunds(Exception):
    pass

def withdraw(balance, amount):
    if amount > balance:
        raise InsufficientFunds(f"balance {balance}, requested {amount}")
    return balance - amount

try:
    withdraw(50, 80)
except InsufficientFunds as error:
    print("Declined:", error)
```

```output
Declined: balance 50, requested 80
```

```quiz
? Which block always runs, whether or not an exception happened?
- else
- except
* finally

? What does `int("3.5")` raise?
* ValueError
- TypeError
- It returns 3
> The string is valid text but not a valid whole number.

? Why avoid a bare `except:`?
- It is slower
* It also catches errors you did not expect, hiding bugs
- It is not valid Python
```
