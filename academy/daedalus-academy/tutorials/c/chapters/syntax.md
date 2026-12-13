# Program Structure

Every C program is a set of *functions*, and one of them is `main`. Statements end with a semicolon, and braces `{ }` group statements into blocks.

```c run
#include <stdio.h>   /* 1. headers */

int square(int n);   /* 2. a declaration */

int main(void) {     /* 3. where the program starts */
    int x = 7;       // a statement ends with ;
    printf("%d squared is %d\n", x, square(x));
    return 0;
}

int square(int n) {  /* 4. the definition */
    return n * n;
}
```

```output
7 squared is 49
```

## The parts

1. **Headers** (`#include`) bring in declarations from the standard library or your own files.
2. **Declarations** tell the compiler a function exists before you call it. Here `square` is defined *after* `main`, so it must be declared first.
3. **`main`** returns `int`. `void` in the brackets means it takes no arguments.
4. **Definitions** hold the actual code.

## Comments

`/* ... */` comments can span several lines. `// ...` comments run to the end of the line (they were added in C99).

## Whitespace and case

C ignores extra spaces and line breaks between tokens, so indent for people, not for the compiler. Names are case-sensitive: `count`, `Count` and `COUNT` are three different names.

## Identifiers

A name may contain letters, digits and `_`, and must not start with a digit. Some words are reserved, such as `int`, `return`, `if`, `while`, `struct` and `sizeof`.

```c run
#include <stdio.h>

int main(void) {
    int apples = 3, Apples = 5;   /* two different variables */
    int total_count = apples + Apples;
    printf("%d\n", total_count);
    return 0;
}
```

```output
8
```

```quiz
? Why must `square` be declared before `main` in the first example?
* Its definition comes after `main`, and C needs to know a function before it is called
- Declarations make functions faster
- main can only call declared functions from other files

? Which name is NOT a valid identifier?
- _total
- count2
* 2count

? Are `Total` and `total` the same variable?
- Yes, C ignores case
* No, C is case-sensitive
- Only inside functions
```
