# C Overview

C is a small, fast language from the early 1970s. It was created at Bell Labs to write the Unix operating system, and today it still runs underneath almost everything: operating system kernels, databases, language runtimes (CPython is written in C), embedded devices and game engines.

C gives you very little *between you and the machine*. There is no garbage collector, no classes and no runtime checks on array bounds. What you get in exchange is control: you decide where every byte lives and when it is freed.

![From source file to running program](images/pipeline.svg)

## Why learn C?

- **You learn how computers work.** Memory addresses, the stack and the heap are not hidden from you.
- **It is everywhere.** Almost every platform has a C compiler, and most other languages can call C code.
- **Other languages borrow from it.** C++, Java, C#, Go, JavaScript and PHP all use its braces, operators and `for` loops.

## A first program

```c run
#include <stdio.h>

int main(void) {
    printf("Hello, C!\n");
    return 0;
}
```

```output
Hello, C!
```

- `#include <stdio.h>` brings in the declarations for standard input and output, including `printf`.
- `main` is where every C program starts. It returns an `int`, and `0` means "everything went fine".
- `\n` is a newline. Unlike `print` in Python, `printf` does not add one for you.

## What this tutorial covers

You start with types, operators and control flow, then move to functions, arrays and strings. The middle of the tutorial is about **pointers**, the idea that makes C both powerful and tricky. You finish with structs, dynamic memory, files and the preprocessor.

```quiz
? What does `return 0;` from `main` usually mean?
- The program printed nothing
* The program finished successfully
- The program should run again

? Which of these does C NOT have built in?
- Pointers
- Functions
* A garbage collector

? Why does `printf("Hello")` need `\n` to end the line?
* printf prints exactly what you give it and adds no newline
- \n makes the text bold
- C lines must end with a backslash
```
