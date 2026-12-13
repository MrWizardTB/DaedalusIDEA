# Formatted Output

`printf` prints a *format string*. Each `%` conversion in the string is replaced by the next argument.

```c run
#include <stdio.h>

int main(void) {
    const char *name = "Ada";
    int year = 1843;
    double score = 97.456;
    printf("%s wrote her notes in %d.\n", name, year);
    printf("Score: %.1f\n", score);
    return 0;
}
```

```output
Ada wrote her notes in 1843.
Score: 97.5
```

## Common conversions

| Conversion | Argument type | Example output |
|---|---|---|
| `%d` | `int` | `42` |
| `%u` | `unsigned` | `42` |
| `%ld` / `%lld` | `long` / `long long` | `9000000000` |
| `%f` | `double` | `3.140000` |
| `%.2f` | `double`, 2 decimals | `3.14` |
| `%e` | `double`, scientific | `3.140000e+00` |
| `%c` | `char` | `A` |
| `%s` | string (`char *`) | `hello` |
| `%x` | `unsigned`, hexadecimal | `ff` |
| `%p` | pointer | an address |
| `%zu` | `size_t` (from `sizeof`) | `8` |
| `%%` | none | `%` |

The argument must match the conversion. Passing a `double` to `%d` prints nonsense, and `-Wall` warns about it.

## Width and alignment

A number between `%` and the letter sets the minimum width. `-` aligns left, and `0` pads with zeros:

```c run
#include <stdio.h>

int main(void) {
    printf("[%5d]\n", 42);
    printf("[%-5d]\n", 42);
    printf("[%05d]\n", 42);
    printf("[%8.3f]\n", 3.14159);
    printf("%-8s|%6s\n", "item", "price");
    printf("%-8s|%6.2f\n", "tea", 2.5);
    return 0;
}
```

```output
[   42]
[42   ]
[00042]
[   3.142]
item    | price
tea     |  2.50
```

## Escape sequences

| Sequence | Meaning |
|---|---|
| `\n` | newline |
| `\t` | tab |
| `\\` | backslash |
| `\"` | double quote |

## Reading input

`scanf` is the mirror of `printf`: `scanf("%d", &n)` reads an integer into `n`. The `&` passes the variable's address so `scanf` can write into it; the Pointers chapter explains why. Examples here print fixed values because Try it runs without a keyboard.

```quiz
? Which conversion prints a double with exactly two decimals?
- %2f
* %.2f
- %d.2

? What does `printf("[%5d]", 42)` print?
* [   42]
- [42   ]
- [00042]

? How do you print a literal percent sign?
- \%
* %%
- %p
```
