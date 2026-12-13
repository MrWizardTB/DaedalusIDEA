# Operators

## Arithmetic

```c run
#include <stdio.h>

int main(void) {
    int a = 17, b = 5;
    printf("%d %d %d %d %d\n", a + b, a - b, a * b, a / b, a % b);
    printf("%.1f\n", 17.0 / 5);
    return 0;
}
```

```output
22 12 85 3 2
3.4
```

Dividing two integers gives an integer: `17 / 5` is `3`, and the remainder is thrown away. `%` gives the remainder. If either side is a `double`, the division is a decimal one.

## Assignment shortcuts

`x += 3` means `x = x + 3`. The same works for `-=`, `*=`, `/=` and `%=`. `x++` and `++x` both add one:

```c run
#include <stdio.h>

int main(void) {
    int x = 5;
    int a = x++;   /* use x, then add 1 */
    int b = ++x;   /* add 1, then use x */
    printf("a=%d b=%d x=%d\n", a, b, x);
    return 0;
}
```

```output
a=5 b=7 x=7
```

## Comparison and logic

Comparisons give `1` (true) or `0` (false). C has no separate boolean type in old code; since C99 you can `#include <stdbool.h>` for `bool`, `true` and `false`.

| Operator | Meaning |
|---|---|
| `==` `!=` | equal, not equal |
| `<` `<=` `>` `>=` | ordering |
| `&&` | and (stops early if the left side is false) |
| `\|\|` | or (stops early if the left side is true) |
| `!` | not |

```c run
#include <stdio.h>
#include <stdbool.h>

int main(void) {
    int age = 20;
    bool adult = age >= 18;
    printf("%d %d %d\n", adult, age == 21, !(age > 30) && adult);
    return 0;
}
```

```output
1 0 1
```

## Bitwise operators

`&`, `|`, `^`, `~`, `<<` and `>>` work on the individual bits of integers. They are common in systems and embedded code:

```c run
#include <stdio.h>

int main(void) {
    unsigned flags = 0;
    flags |= 1u << 2;      /* set bit 2 */
    flags |= 1u << 0;      /* set bit 0 */
    printf("%u\n", flags);           /* 0b101 */
    printf("%u\n", flags & (1u << 2) ? 1u : 0u);
    return 0;
}
```

```output
5
1
```

> A classic bug is writing `if (x = 5)` instead of `if (x == 5)`. The first one *assigns* 5 and is always true. `-Wall` warns about it.

```quiz
? What is `17 / 5` in C when both are ints?
- 3.4
* 3
- 4

? After `int x = 5; int a = x++;`, what is `a`?
* 5
- 6
- 4

? What is the value of `7 % 3`?
- 2.33
- 3
* 1
```
