# Lookahead and Lookbehind

Lookarounds check what comes **before or after** a position without including it in the match.

| Syntax | Name | Succeeds if… |
|---|---|---|
| `X(?=Y)` | lookahead | X is followed by Y |
| `X(?!Y)` | negative lookahead | X is not followed by Y |
| `(?<=Y)X` | lookbehind | X is preceded by Y |
| `(?<!Y)X` | negative lookbehind | X is not preceded by Y |

```python run
import re

prices = "Items: 40 USD, 25 EUR, 99 USD, 10 GBP"
print(re.findall(r"\d+(?= USD)", prices))      # numbers followed by " USD"
print(re.findall(r"\d+(?! USD)\b", prices))    # numbers not followed by " USD"
print(re.findall(r"(?<=\$)\d+", "cost $40, tax $5, 7 items"))
print(re.findall(r"(?<!\$)\b\d+", "cost $40, tax $5, 7 items"))
```

```output
['40', '99']
['25', '10']
['40', '5']
['7']
```

![A lookahead checks ahead without consuming text](images/lookahead.svg)

## Checking several rules at once

Lookaheads at the start of a pattern each check one rule against the whole text. This is the classic password check:

```python run
import re

strong = re.compile(r"^(?=.*[a-z])(?=.*[A-Z])(?=.*\d).{8,}$")
for pw in ["password", "Password1", "Pass1", "PASSWORD123", "maze2Labyrinth"]:
    print(f"{pw:15} {'ok' if strong.match(pw) else 'weak'}")
```

```output
password        weak
Password1       ok
Pass1           weak
PASSWORD123     weak
maze2Labyrinth  ok
```

Each `(?=.*X)` looks ahead from the start for an X, then the engine returns to the start for the next check. Finally `.{8,}` requires at least eight characters.

## Formatting numbers

Lookarounds can match a position between characters. Here: every position followed by a multiple of three digits up to the end, but not at the start:

```python run
import re

for n in ["1234567", "1000", "999"]:
    print(re.sub(r"\B(?=(\d{3})+$)", ",", n))
```

```output
1,234,567
1,000
999
```

Python lookbehinds must have a fixed width: `(?<=\$)` is fine, `(?<=\$+)` is not.

```quiz
? What does \d+(?= USD) match in "40 USD"?
* 40
- 40 USD
- USD

? What does (?<!\$)\b\d+ skip?
* Numbers directly after a dollar sign
- All numbers
- Numbers followed by a dollar sign

? Do lookarounds become part of the match?
- Yes
* No, they only check the surroundings
- Only lookbehinds do
```
