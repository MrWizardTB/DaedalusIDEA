# Lifetimes

Every reference in Rust has a *lifetime*: the part of the program during which it is valid. Most of the time the compiler works lifetimes out by itself. You only write them when a function or struct holds references and the compiler cannot tell how they relate.

## The problem lifetimes solve

This function returns one of two string slices. Which one depends on the values, so the compiler cannot know whether the result borrows from `a` or from `b`:

```rust
fn longest(a: &str, b: &str) -> &str {   // error: missing lifetime specifier
    if a.len() > b.len() { a } else { b }
}
```

## Lifetime annotations

A lifetime parameter is written with an apostrophe, usually `'a`. This signature says: the result lives as long as **both** inputs are alive.

```rust run
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let first = String::from("a long string");
    let result;
    {
        let second = String::from("short");
        result = longest(&first, &second);
        println!("{result}");
    }
}
```

```output
a long string
```

Annotations do not change how long anything lives; they describe the relationship so the compiler can check it. If `result` were used after the inner block, where `second` is already dropped, the program would not compile.

## Elision rules

You rarely write lifetimes because of three *elision* rules:

1. Each reference parameter gets its own lifetime.
2. If there is exactly one reference parameter, the output gets its lifetime.
3. If a method has `&self`, the output gets the lifetime of `self`.

```rust run
fn first_line(text: &str) -> &str {   // rule 2: no annotation needed
    text.lines().next().unwrap_or("")
}

fn main() {
    println!("{}", first_line("one\ntwo"));
}
```

```output
one
```

## Structs that hold references

A struct that stores a reference needs a lifetime parameter: the struct cannot outlive the data it points to.

```rust run
struct Excerpt<'a> {
    part: &'a str,
}

impl<'a> Excerpt<'a> {
    fn words(&self) -> usize {
        self.part.split_whitespace().count()
    }
}

fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first = novel.split('.').next().unwrap();
    let e = Excerpt { part: first };
    println!("{:?} has {} words", e.part, e.words());
}
```

```output
"Call me Ishmael" has 3 words
```

## 'static

`'static` means the data lives for the whole program. String literals are `&'static str` because they are stored in the program itself:

```rust run
fn greeting() -> &'static str {
    "hello forever"
}

fn main() {
    println!("{}", greeting());
}
```

```output
hello forever
```

> When the compiler complains about lifetimes, the fix is often to return an owned value (`String` instead of `&str`) or to restructure who owns what, not to add more annotations.

```quiz
? What do lifetime annotations do?
- Make values live longer
* Describe how the lifetimes of references relate, so the compiler can check them
- Free memory earlier

? Why does `fn first(s: &str) -> &str` need no annotation?
* With one reference parameter, the output borrows from it (elision)
- &str never needs lifetimes
- The compiler ignores lifetimes in short functions

? What is the lifetime of a string literal?
- 'a
* 'static
- It has none
```
