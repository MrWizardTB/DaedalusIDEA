# Functions

Functions are declared with `fn`. Names use `snake_case`, and every parameter must have a type.

```rust run
fn greet(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    greet("Ada");
    greet("Grace");
}
```

```output
Hello, Ada!
Hello, Grace!
```

Functions can be defined in any order; `main` can call a function written below it.

## Return values

The return type follows `->`. The **last expression** of the body, written *without* a semicolon, is the return value:

```rust run
fn square(x: i32) -> i32 {
    x * x
}

fn area(w: f64, h: f64) -> f64 {
    w * h
}

fn main() {
    println!("{}", square(7));
    println!("{}", area(2.5, 4.0));
}
```

```output
49
10
```

`return` exits early; use it when you need to leave before the end.

## Statements and expressions

This distinction matters in Rust:

- A **statement** performs an action and has no value: `let x = 5;`
- An **expression** evaluates to a value: `5 + 1`, a function call, a block `{ ... }`, even an `if`.

Adding a semicolon turns an expression into a statement. That is why `x * x` must not end with `;` above.

```rust run
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

```output
y is 4
```

## Returning several values

Return a tuple and destructure it:

```rust run
fn min_max(values: &[i32]) -> (i32, i32) {
    let mut lo = values[0];
    let mut hi = values[0];
    for &v in values {
        if v < lo {
            lo = v;
        }
        if v > hi {
            hi = v;
        }
    }
    (lo, hi)
}

fn main() {
    let (lo, hi) = min_max(&[7, 2, 9, 4]);
    println!("{lo} {hi}");
}
```

```output
2 9
```

## Early return

```rust run
fn describe(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    for n in [-3, 0, 8] {
        println!("{n} is {}", describe(n));
    }
}
```

```output
-3 is negative
0 is zero
8 is positive
```

## Recursion

```rust run
fn fib(n: u64) -> u64 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

fn main() {
    println!("{}", fib(20));
}
```

```output
6765
```

```quiz
? What does this function return? `fn f() -> i32 { 5; }`
- 5
* It does not compile: the semicolon makes the body return `()`
- 0

? How do you declare a parameter `n` of type `u32`?
- fn f(u32 n)
* fn f(n: u32)
- fn f(n -> u32)

? Is an `if` block an expression in Rust?
* Yes, it can produce a value
- No, only function calls are expressions
```
