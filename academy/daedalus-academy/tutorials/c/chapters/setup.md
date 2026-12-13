# Compiling and Running C

C is a *compiled* language: a compiler turns your source file into a machine-code program, and you then run that program. Nothing interprets your `.c` file line by line.

## Installing a compiler

| System | What to install | Command |
|---|---|---|
| Linux | GCC or Clang | `sudo apt install build-essential` |
| macOS | Clang (Xcode tools) | `xcode-select --install` |
| Windows | GCC (MSYS2) or MSVC | install MSYS2, then `pacman -S mingw-w64-ucrt-x86_64-gcc` |

Check that it works:

```bash
cc --version
```

## Compile, then run

Save a program as `hello.c`, then:

```bash
cc -std=c11 -Wall hello.c -o hello
./hello
```

- `-std=c11` picks the language version (C11).
- `-Wall` turns on the common warnings. Always use it: warnings in C are often real bugs.
- `-o hello` names the output program. Without it you get `a.out`.

In this Academy, **Try it** does both steps for you and shows the output in the Run window.

```c run
#include <stdio.h>

int main(void) {
    printf("Compiled and running.\n");
    printf("2 + 2 = %d\n", 2 + 2);
    return 0;
}
```

```output
Compiled and running.
2 + 2 = 4
```

## When it does not compile

The compiler reports errors with a file name, a line and a column, for example `hello.c:4:5: error: expected ';'`. Fix the **first** error first: one missing semicolon can cause a long list of errors after it.

```quiz
? What does the `-o` option choose?
- The optimisation level
* The name of the program the compiler writes
- The C standard version

? Why should you compile with `-Wall`?
- It makes the program run faster
* It turns on warnings that often point to real bugs
- It is required to use printf

? The compiler lists ten errors. Which should you fix first?
* The first one
- The last one
- The longest one
```
