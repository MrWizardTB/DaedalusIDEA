# Hello, World Explained

Let's take the smallest Rust program apart, then learn how to print values, which every later example relies on.

```rust run
fn main() {
    println!("Hello, world!");
}
```

```output
Hello, world!
```

- `fn main()` declares a function called `main` with no parameters. Execution starts here.
- The body is inside `{ }`.
- `println!("...");` prints a line. The statement ends with a semicolon.
- Rust code is indented with four spaces; `rustfmt` formats it for you.

## Printing values

`println!` takes a *format string*; each `{}` is replaced by the next argument. Variables can also be named directly inside the braces.

```rust run
fn main() {
    let name = "Ferris";
    let age = 8;
    println!("{} is {} years old", name, age);
    println!("{name} is {age} years old");
    println!("{0} and {0} again, then {1}", "one", "two");
}
```

```output
Ferris is 8 years old
Ferris is 8 years old
one and one again, then two
```

## Formatting options

| Format | Meaning | Example output |
|---|---|---|
| `{:?}` | Debug output | `[1, 2]` |
| `{:#?}` | Pretty debug output | one item per line |
| `{:.2}` | Two decimals | `3.14` |
| `{:>6}` | Right-align in 6 columns | `    42` |
| `{:<6}` | Left-align | `42    ` |
| `{:06}` | Pad with zeros | `000042` |
| `{:x}`, `{:b}` | Hexadecimal, binary | `ff`, `101` |

```rust run
fn main() {
    let pi = 3.14159;
    let list = vec![1, 2, 3];
    println!("{:.2}", pi);
    println!("[{:>5}] [{:<5}] [{:^5}]", 42, 42, 42);
    println!("{:05}", 7);
    println!("{:x} {:b} {:o}", 255, 5, 8);
    println!("{:?}", list);
}
```

```output
3.14
[   42] [42   ] [ 42  ]
00007
ff 101 10
[1, 2, 3]
```

## print!, eprintln! and format!

- `print!` prints without a new line.
- `eprintln!` prints to standard error (red in the Run console).
- `format!` builds a `String` instead of printing it.

```rust run
fn main() {
    print!("no newline, ");
    println!("then a newline");
    let message = format!("{}-{}", "abc", 123);
    println!("{message}");
    eprintln!("this goes to standard error");
}
```

```output
no newline, then a newline
abc-123
```

## Comments

```rust run
// A line comment.
/* A block comment. */

/// A documentation comment: it documents the item below it.
fn main() {
    println!("comments are ignored"); // also here
}
```

```output
comments are ignored
```

```quiz
? What does `{:?}` print?
- The value in hexadecimal
* The Debug representation of a value
- A question mark

? Which macro builds a String without printing it?
- string!
* format!
- println!

? What does `println!("{:.1}", 2.71)` print?
- 2.71
* 2.7
- 3
```
