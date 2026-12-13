# Scope and Storage

*Scope* is where a name can be used. *Storage duration* is how long the variable lives.

## Block scope

A variable declared inside `{ }` exists only inside those braces:

```c run
#include <stdio.h>

int main(void) {
    int x = 1;
    {
        int x = 2;          /* a new x that hides the outer one */
        printf("inner x = %d\n", x);
    }
    printf("outer x = %d\n", x);
    for (int i = 0; i < 2; i++) { }
    /* i does not exist here */
    return 0;
}
```

```output
inner x = 2
outer x = 1
```

## Global variables

A variable declared outside every function is *global*: every function in the file can use it, and it lives for the whole run. Globals start at zero if you do not initialise them. Use them sparingly, because any function can change them.

```c run
#include <stdio.h>

int calls;   /* global, starts at 0 */

void work(void) {
    calls++;
}

int main(void) {
    work();
    work();
    work();
    printf("work ran %d times\n", calls);
    return 0;
}
```

```output
work ran 3 times
```

## static locals

A `static` local variable is created once and keeps its value between calls, but it can only be used inside its function:

```c run
#include <stdio.h>

int next_id(void) {
    static int id = 100;
    return id++;
}

int main(void) {
    printf("%d\n", next_id());
    printf("%d\n", next_id());
    printf("%d\n", next_id());
    return 0;
}
```

```output
100
101
102
```

## Summary

| Declared | Lives | Visible in |
|---|---|---|
| inside a block | until the block ends | that block |
| `static` inside a function | the whole run | that function |
| outside functions | the whole run | the whole file (and others, with `extern`) |
| `static` outside functions | the whole run | only this file |

```quiz
? What value does an uninitialised global int start with?
* 0
- Whatever was in memory
- -1

? How many times does `static int id = 100;` set id to 100?
* Once
- On every call
- Never

? Can code after a `for (int i = 0; …)` loop read `i`?
- Yes
* No, i only exists inside the loop
- Only if the loop ran at least once
```
