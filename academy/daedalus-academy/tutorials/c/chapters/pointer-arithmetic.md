# Pointers and Arrays

In most expressions an array's name turns into a pointer to its first element. That is why `a[i]` and `*(a + i)` mean exactly the same thing.

```c run
#include <stdio.h>

int main(void) {
    int a[] = {10, 20, 30, 40};
    int *p = a;                 /* same as &a[0] */

    printf("%d %d\n", a[2], *(p + 2));
    p++;                        /* move to the next int */
    printf("%d\n", *p);
    return 0;
}
```

```output
30 30
20
```

## Pointer arithmetic counts elements

Adding 1 to an `int *` moves it forward by one `int` (4 bytes here), not by one byte. The compiler scales by the size of the type:

![p + 1 moves by sizeof(int) bytes](images/pointer-arithmetic.svg)

```c run
#include <stdio.h>

int main(void) {
    int a[3];
    double d[3];
    printf("int step:    %td bytes\n", (char *)(a + 1) - (char *)a);
    printf("double step: %td bytes\n", (char *)(d + 1) - (char *)d);
    printf("elements between: %td\n", &a[2] - &a[0]);
    return 0;
}
```

```output
int step:    4 bytes
double step: 8 bytes
elements between: 2
```

## Walking an array with a pointer

```c run
#include <stdio.h>

int sum(const int *begin, const int *end) {
    int total = 0;
    for (const int *p = begin; p != end; p++) {
        total += *p;
    }
    return total;
}

int main(void) {
    int v[] = {1, 2, 3, 4, 5};
    printf("%d\n", sum(v, v + 5));
    return 0;
}
```

```output
15
```

## Strings and pointers

A string literal is an array of `char` too, so string functions work with `char *`. Here is `strlen` written by hand:

```c run
#include <stdio.h>

size_t my_strlen(const char *s) {
    const char *p = s;
    while (*p != '\0') p++;
    return p - s;
}

int main(void) {
    printf("%zu\n", my_strlen("labyrinth"));
    return 0;
}
```

```output
9
```

## const and pointers

`const int *p` means "I will not change what `p` points to". Use it for parameters that only read, as in `sum` above; the compiler then stops accidental writes.

```quiz
? What is `*(a + 3)` the same as?
- a + 3
* a[3]
- &a[3]

? `int *p` holds 1000 (an address) and ints are 4 bytes. What is `p + 2`?
- 1002
* 1008
- 1004

? What does `const int *p` promise?
* The code will not modify the int that p points to
- p will never point anywhere else
- The int is stored in read-only memory
```
