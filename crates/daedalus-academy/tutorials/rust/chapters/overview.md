# Rust Overview

Rust is a systems programming language focused on three goals: **speed**, **memory safety** and **safe concurrency**. It compiles to native machine code like C and C++, but its compiler prevents whole families of bugs, such as dangling pointers, data races and use-after-free, before the program ever runs.

Rust started at Mozilla, reached version 1.0 in 2015, and is now used in operating systems, browsers, command-line tools, game engines, embedded devices and web services.

## What makes Rust different?

- **No garbage collector.** Memory is freed automatically at well-defined points, decided at compile time by the *ownership* rules.
- **Zero-cost abstractions.** Iterators, generics and closures compile down to code as fast as hand-written loops.
- **A strict, helpful compiler.** Error messages explain what went wrong and often suggest the fix.
- **Great tooling.** `cargo` builds, tests, documents and publishes code; `rustfmt` and `clippy` keep it tidy.

## Your first program

```rust run
fn main() {
    println!("Hello, Rust!");
}
```

```output
Hello, Rust!
```

Every Rust program starts in the `main` function. `println!` is a *macro* (note the `!`) that prints a line of text.

## A slightly bigger taste

```rust run
fn main() {
    let languages = ["Rust", "Python", "Go"];

    for (i, name) in languages.iter().enumerate() {
        println!("{}. {} has {} letters", i + 1, name, name.len());
    }

    let total: usize = languages.iter().map(|s| s.len()).sum();
    println!("{total} letters in all");
}
```

```output
1. Rust has 4 letters
2. Python has 6 letters
3. Go has 2 letters
12 letters in all
```

## How to use this tutorial

Rust has a reputation for a steep learning curve, mostly because of *ownership*. This tutorial takes it slowly: the basics first, then three chapters devoted to ownership, then everything that builds on it. Each **Try it** compiles the example with `rustc` and runs it.

> If something does not compile, read the compiler's message from the top. It is usually right, and very often tells you exactly what to change.

```quiz
? What does Rust use instead of a garbage collector?
- Reference counting for every value
* Ownership rules checked at compile time
- Manual `free()` calls

? Why does `println!` end with an exclamation mark?
- It prints in bold
* It is a macro, not a function
- It flushes the output immediately

? Where does every Rust program start running?
* In the `main` function
- At the first line of the file
- In a function called `start`
```
