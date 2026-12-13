# The Preprocessor

Before the compiler sees your code, the **preprocessor** runs over it. Lines starting with `#` are instructions for it: include files, define macros and choose which code to compile.

## #include

`#include <stdio.h>` pastes in a standard header. `#include "mylib.h"` looks in your project folder first. Headers usually hold prototypes, types and macros, and an *include guard* stops a header being pasted twice:

```c
#ifndef MYLIB_H
#define MYLIB_H

int add(int a, int b);

#endif
```

## Macros

`#define` replaces a name with text everywhere after it:

```c run
#include <stdio.h>

#define MAX_USERS 100
#define SQUARE(x) ((x) * (x))

int main(void) {
    printf("%d\n", MAX_USERS);
    printf("%d\n", SQUARE(3 + 1));
    return 0;
}
```

```output
100
16
```

The extra brackets in `SQUARE` matter. Without them, `x * x` with `x` = `3 + 1` would expand to `3 + 1 * 3 + 1`, which is 7:

```c run
#include <stdio.h>

#define BAD_SQUARE(x) x * x

int main(void) {
    printf("%d\n", BAD_SQUARE(3 + 1));
    return 0;
}
```

```output
7
```

Macros are text replacement, not functions. For values, prefer `const` variables or `enum`s; for small computations, prefer `static inline` functions, which the compiler type-checks.

## Conditional compilation

```c run
#include <stdio.h>

#define DEBUG 1

int main(void) {
#if DEBUG
    printf("debug build\n");
#else
    printf("release build\n");
#endif

#ifdef __STDC_VERSION__
    printf("C standard: %ld\n", __STDC_VERSION__);
#endif
    return 0;
}
```

```output
debug build
C standard: 201112
```

## Built-in macros

`__FILE__`, `__LINE__` and `__func__` (a variable, strictly) tell you where you are, which is handy in error messages:

```c run
#include <stdio.h>

#define LOG(msg) printf("%s:%d %s\n", __func__, __LINE__, msg)

int main(void) {
    LOG("starting");
    return 0;
}
```

```output
main:6 starting
```

```quiz
? When does the preprocessor run?
* Before the compiler, on the source text
- After the program starts
- While linking

? What does `BAD_SQUARE(3 + 1)` give with `#define BAD_SQUARE(x) x * x`?
- 16
* 7
- 10

? What does an include guard prevent?
- Including standard headers
* The same header being pasted in twice
- Macros being redefined
```
