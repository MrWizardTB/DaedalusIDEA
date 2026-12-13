# Structures

A `struct` groups related values, possibly of different types, into one new type.

```c run
#include <stdio.h>

struct point {
    double x;
    double y;
};

int main(void) {
    struct point a = {1.0, 2.0};
    struct point b = {.x = 4.0, .y = 6.0};   /* designated initialisers */
    printf("a = (%.1f, %.1f)\n", a.x, a.y);
    b.y = 7.5;
    printf("b = (%.1f, %.1f)\n", b.x, b.y);
    return 0;
}
```

```output
a = (1.0, 2.0)
b = (4.0, 7.5)
```

## Structs in functions

Structs are copied when passed by value, like any other variable. For big structs, or to change the original, pass a pointer and use `->`, which is short for `(*p).field`:

```c run
#include <stdio.h>

struct account {
    char owner[32];
    double balance;
};

void deposit(struct account *acc, double amount) {
    acc->balance += amount;
}

void print_account(const struct account *acc) {
    printf("%s: %.2f\n", acc->owner, acc->balance);
}

int main(void) {
    struct account a = {"Ada", 100.0};
    deposit(&a, 25.5);
    print_account(&a);
    return 0;
}
```

```output
Ada: 125.50
```

## Arrays of structs

```c run
#include <stdio.h>

struct item {
    const char *name;
    int qty;
    double price;
};

int main(void) {
    struct item cart[] = {
        {"tea", 2, 3.50},
        {"bread", 1, 2.25},
        {"jam", 3, 4.00},
    };
    double total = 0;
    for (int i = 0; i < 3; i++) {
        total += cart[i].qty * cart[i].price;
    }
    printf("total: %.2f\n", total);
    return 0;
}
```

```output
total: 21.25
```

## Layout and padding

Fields are stored in the order you declare them, but the compiler may add *padding* bytes so that each field is properly aligned. A struct can therefore be larger than the sum of its fields:

![A char, then 3 padding bytes, then an int](images/struct-padding.svg)

```c run
#include <stdio.h>

struct a { char c; int n; char d; };
struct b { int n; char c; char d; };

int main(void) {
    printf("%zu %zu\n", sizeof(struct a), sizeof(struct b));
    return 0;
}
```

```output
12 8
```

Ordering fields from largest to smallest often saves space.

```quiz
? What is `p->x` short for?
- &p.x
* (*p).x
- *p.x

? Why pass a struct to a function by pointer?
* To avoid copying it and to let the function change the original
- Structs cannot be passed by value
- So the fields become const

? Why can `sizeof(struct)` be more than the sum of its fields?
- The struct stores its own name
* The compiler adds padding to align the fields
- Each field has a hidden length
```
