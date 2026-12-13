# Enums, Unions and typedef

## enum

An `enum` gives names to a set of integer constants. It makes code readable and works well with `switch`:

```c run
#include <stdio.h>

enum color { RED, GREEN, BLUE };          /* 0, 1, 2 */
enum http { OK = 200, NOT_FOUND = 404 };  /* chosen values */

const char *color_name(enum color c) {
    switch (c) {
    case RED: return "red";
    case GREEN: return "green";
    case BLUE: return "blue";
    }
    return "?";
}

int main(void) {
    enum color c = GREEN;
    printf("%d %s\n", c, color_name(c));
    printf("%d\n", NOT_FOUND);
    return 0;
}
```

```output
1 green
404
```

## typedef

`typedef` gives a type a new name. It is often used to drop the `struct` keyword:

```c run
#include <stdio.h>

typedef struct {
    int w, h;
} Size;

typedef unsigned char byte;

int area(Size s) {
    return s.w * s.h;
}

int main(void) {
    Size s = {3, 4};
    byte b = 255;
    printf("area %d, byte %d\n", area(s), b);
    return 0;
}
```

```output
area 12, byte 255
```

## union

All fields of a `union` share the **same** memory, so a union is as big as its largest field and holds one field at a time. Pair it with an `enum` that records which field is in use (a *tagged union*):

![struct fields sit side by side; union fields overlap](images/union.svg)

```c run
#include <stdio.h>

typedef enum { INT, REAL } Kind;

typedef struct {
    Kind kind;
    union {
        int i;
        double d;
    } as;
} Value;

void print_value(Value v) {
    if (v.kind == INT) printf("int %d\n", v.as.i);
    else printf("real %.2f\n", v.as.d);
}

int main(void) {
    Value a = {INT, {.i = 7}};
    Value b = {REAL, {.d = 2.5}};
    print_value(a);
    print_value(b);
    printf("sizeof union: %zu\n", sizeof a.as);
    return 0;
}
```

```output
int 7
real 2.50
sizeof union: 8
```

```quiz
? What values do `enum { A, B, C }` get?
* 0, 1, 2
- 1, 2, 3
- They have no integer value

? How big is a union of an int and a double?
- The sum of both sizes
* The size of the largest field
- Always 4 bytes

? What does `typedef struct { … } Size;` let you write?
- struct Size s;
* Size s;
- typedef Size s;
```
