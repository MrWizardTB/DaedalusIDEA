# Pointers

Every variable lives at an **address** in memory. A pointer is a variable that holds an address.

- `&x` gives the address of `x`.
- `int *p` declares `p` as a pointer to an `int`.
- `*p` follows the pointer: it is the `int` that `p` points to.

```c run
#include <stdio.h>

int main(void) {
    int x = 42;
    int *p = &x;

    printf("x  = %d\n", x);
    printf("*p = %d\n", *p);

    *p = 7;               /* writes into x through p */
    printf("x is now %d\n", x);
    printf("p points at x: %s\n", p == &x ? "yes" : "no");
    return 0;
}
```

```output
x  = 42
*p = 42
x is now 7
p points at x: yes
```

![p holds the address of x; *p reaches x itself](images/pointer.svg)

## Changing the caller's variable

Arguments are copies, but a copy of an *address* still points at the original. That is how `swap` works, and why `scanf("%d", &n)` needs the `&`:

```c run
#include <stdio.h>

void swap(int *a, int *b) {
    int tmp = *a;
    *a = *b;
    *b = tmp;
}

int main(void) {
    int x = 1, y = 2;
    swap(&x, &y);
    printf("x=%d y=%d\n", x, y);
    return 0;
}
```

```output
x=2 y=1
```

## Returning several results

A function returns one value, but it can fill in others through pointers:

```c run
#include <stdio.h>

void min_max(const int *a, int n, int *lo, int *hi) {
    *lo = *hi = a[0];
    for (int i = 1; i < n; i++) {
        if (a[i] < *lo) *lo = a[i];
        if (a[i] > *hi) *hi = a[i];
    }
}

int main(void) {
    int v[] = {8, 3, 12, 5};
    int lo, hi;
    min_max(v, 4, &lo, &hi);
    printf("min %d, max %d\n", lo, hi);
    return 0;
}
```

```output
min 3, max 12
```

## NULL

`NULL` is a pointer that points nowhere. Use it for "no value yet", and check for it before you follow a pointer: dereferencing `NULL` crashes the program.

```c run
#include <stdio.h>

void show(const int *p) {
    if (p == NULL) {
        printf("nothing to show\n");
        return;
    }
    printf("value: %d\n", *p);
}

int main(void) {
    int n = 5;
    show(&n);
    show(NULL);
    return 0;
}
```

```output
value: 5
nothing to show
```

```quiz
? If `int *p = &x;`, what is `*p`?
- The address of x
* The value stored in x
- The address of p

? Why does `scanf("%d", &n)` need the `&`?
* scanf needs n's address so it can write into n
- & converts the input to a number
- It marks n as an output variable for printf

? What happens when you dereference a NULL pointer?
- You get 0
* The program usually crashes
- The compiler refuses to build the program
```
