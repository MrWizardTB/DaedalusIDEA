# Functions

A function has a return type, a name, parameters and a body. You define it once and call it as often as you like.

```c run
#include <stdio.h>

double average(int a, int b) {
    return (a + b) / 2.0;
}

void greet(const char *name) {      /* void: returns nothing */
    printf("Hello, %s!\n", name);
}

int main(void) {
    greet("Grace");
    printf("%.1f\n", average(3, 4));
    return 0;
}
```

```output
Hello, Grace!
3.5
```

## Prototypes

The compiler reads a file from top to bottom. To call a function that is defined further down, or in another file, declare its *prototype* first: the header line followed by `;`. Header files (`.h`) are mostly lists of prototypes.

```c
int max(int a, int b);   /* prototype */
```

## Arguments are copies

C passes arguments **by value**: the function gets a copy, so changing a parameter does not change the caller's variable.

```c run
#include <stdio.h>

void try_to_double(int n) {
    n = n * 2;
    printf("inside: %d\n", n);
}

int main(void) {
    int x = 10;
    try_to_double(x);
    printf("outside: %d\n", x);
    return 0;
}
```

```output
inside: 20
outside: 10
```

![Each call gets its own stack frame with copies of the arguments](images/stack-frames.svg)

To let a function change the caller's variable, pass its **address** instead. The Pointers chapter shows how.

## Returning early

`return` leaves the function at once. It is often clearer to handle the special cases first:

```c run
#include <stdio.h>

const char *grade(int score) {
    if (score >= 90) return "A";
    if (score >= 80) return "B";
    if (score >= 70) return "C";
    return "F";
}

int main(void) {
    printf("%s %s %s\n", grade(95), grade(81), grade(12));
    return 0;
}
```

```output
A B F
```

```quiz
? What does a `void` return type mean?
* The function returns no value
- The function takes no parameters
- The function may return anything

? A function sets its parameter `n = 0`. What happens to the caller's variable?
- It also becomes 0
* Nothing: the parameter is a copy
- The program does not compile

? Why write a prototype?
- To make the function faster
* So the function can be called before its definition appears
- To make the function private
```
