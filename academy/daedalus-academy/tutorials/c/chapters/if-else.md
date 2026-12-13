# Conditions

`if` runs a block when its condition is true. In C, *true* means "not zero".

```c run
#include <stdio.h>

int main(void) {
    int temp = 31;
    if (temp > 30) {
        printf("Hot\n");
    } else if (temp > 15) {
        printf("Mild\n");
    } else {
        printf("Cold\n");
    }
    return 0;
}
```

```output
Hot
```

![if / else if / else as a flowchart](images/if-else.svg)

The conditions are checked top to bottom, and only the **first** true branch runs.

## Braces

Without braces, `if` controls only the next statement. That is a common source of bugs, so always write the braces:

```c
if (ready)
    start();
    log();      /* runs every time, despite the indentation */
```

## The conditional operator

`cond ? a : b` is an expression: it gives `a` when `cond` is true and `b` otherwise.

```c run
#include <stdio.h>

int main(void) {
    int n = 7;
    const char *kind = (n % 2 == 0) ? "even" : "odd";
    printf("%d is %s\n", n, kind);
    int bigger = (n > 10) ? n : 10;
    printf("max(n, 10) = %d\n", bigger);
    return 0;
}
```

```output
7 is odd
max(n, 10) = 10
```

## Zero is false

Any non-zero number counts as true, so `if (count)` means `if (count != 0)`, and a pointer in a condition is true when it is not `NULL`.

```c run
#include <stdio.h>

int main(void) {
    int items = 0;
    if (!items) {
        printf("The cart is empty\n");
    }
    return 0;
}
```

```output
The cart is empty
```

```quiz
? temp is 40. Which branches of the first example run?
* Only "Hot"
- "Hot" and "Mild"
- All three

? What does `if (count)` test?
- That count was declared
* That count is not zero
- That count is positive

? What is `(5 > 3) ? 10 : 20`?
* 10
- 20
- 1
```
