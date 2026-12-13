# Variables and Types

A variable is a named piece of memory with a **type**. The type tells the compiler how many bytes the variable uses and what the bytes mean.

```c run
#include <stdio.h>

int main(void) {
    int age = 30;
    double price = 19.99;
    char grade = 'A';
    printf("age=%d price=%.2f grade=%c\n", age, price, grade);
    return 0;
}
```

```output
age=30 price=19.99 grade=A
```

## The basic types

| Type | Typical size | Holds |
|---|---|---|
| `char` | 1 byte | one character, or a small integer |
| `short` | 2 bytes | integer |
| `int` | 4 bytes | integer (the everyday choice) |
| `long long` | 8 bytes | big integer |
| `float` | 4 bytes | decimal, about 7 digits |
| `double` | 8 bytes | decimal, about 15 digits |

Sizes depend on the platform; `sizeof` tells you the real size in bytes:

```c run
#include <stdio.h>

int main(void) {
    printf("char:   %zu\n", sizeof(char));
    printf("int:    %zu\n", sizeof(int));
    printf("double: %zu\n", sizeof(double));
    return 0;
}
```

```output
char:   1
int:    4
double: 8
```

![A variable is a labelled box of bytes at an address](images/variable-box.svg)

## Signed and unsigned

Integer types are `signed` by default and can be negative. `unsigned` types cannot, but go twice as high. An unsigned value that goes below zero *wraps around*:

```c run
#include <stdio.h>

int main(void) {
    unsigned int u = 0;
    u = u - 1;
    printf("%u\n", u);
    return 0;
}
```

```output
4294967295
```

## Always initialise

A local variable that you do not initialise holds whatever bytes were already in that memory. Reading it is a bug. Give every variable a value when you declare it.

## Constants

`const` makes a variable read-only. The compiler refuses any later assignment:

```c
const double PI = 3.14159;
PI = 3;   /* error: assignment of read-only variable */
```

```quiz
? Which type would you pick for a price like 19.99?
- int
- char
* double

? What does `sizeof(int)` give you?
* The number of bytes an int uses on this platform
- The largest int value
- The number of int variables in the program

? What happens when an unsigned int at 0 has 1 subtracted?
- It becomes -1
* It wraps around to the largest unsigned value
- The program stops with an error
```
