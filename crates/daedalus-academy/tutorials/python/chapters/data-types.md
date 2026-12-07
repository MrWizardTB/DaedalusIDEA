# Data Types

Every value in Python has a *type* that decides what you can do with it. The built-in `type()` function tells you the type of any value.

```python run
print(type(42))
print(type(3.14))
print(type("hello"))
print(type(True))
print(type(None))
```

```output
<class 'int'>
<class 'float'>
<class 'str'>
<class 'bool'>
<class 'NoneType'>
```

## The built-in types

| Type | Example | Used for |
|---|---|---|
| `int` | `42`, `-7` | Whole numbers of any size |
| `float` | `3.14`, `2e-3` | Numbers with a fraction |
| `complex` | `2+3j` | Complex numbers |
| `str` | `"text"` | Text |
| `bool` | `True`, `False` | Yes/no values |
| `list` | `[1, 2, 3]` | An ordered, changeable collection |
| `tuple` | `(1, 2)` | An ordered, fixed collection |
| `dict` | `{"a": 1}` | Key → value pairs |
| `set` | `{1, 2}` | Unique values, no order |
| `NoneType` | `None` | "No value" |

## Converting between types

Call the type like a function to convert a value. Conversions that make no sense raise an error.

```python run
print(int("25") + 5)
print(float("2.5") * 2)
print(str(99) + " bottles")
print(int(7.9))
print(bool(0), bool(17), bool(""), bool("no"))
```

```output
30
5.0
99 bottles
7
False True False True
```

Note that `int(7.9)` *cuts off* the fraction; it does not round.

## Truthiness

In a condition every value counts as true or false. These are **false**: `False`, `None`, `0`, `0.0`, the empty string `""` and empty collections like `[]` and `{}`. Everything else is true.

```python run
for value in [0, 1, "", "hi", [], [0]]:
    print(repr(value), "is", "truthy" if value else "falsy")
```

```output
0 is falsy
1 is truthy
'' is falsy
'hi' is truthy
[] is falsy
[0] is truthy
```

## Checking a type

`isinstance()` asks whether a value is of a type, and is usually better than comparing `type()` results:

```python run
value = 3.0
print(isinstance(value, float))
print(isinstance(value, (int, float)))
```

```output
True
True
```

```quiz
? What does `type("42")` return?
- <class 'int'>
* <class 'str'>
- <class 'number'>

? What is `int(9.99)`?
* 9
- 10
- 9.99
> Converting a float to `int` drops the fraction instead of rounding.

? Which value is *truthy*?
- 0
- ""
* "0"
> A non-empty string is true, even if it contains the character 0.
```
