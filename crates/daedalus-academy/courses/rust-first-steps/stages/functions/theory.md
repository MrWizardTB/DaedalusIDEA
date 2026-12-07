# Functions and values

A Rust program is built from **functions**. Each one names its inputs and
their types, and the type it returns after `->`:

```rust
fn double(x: i32) -> i32 {
    x * 2
}
```

The body is a block, and a block has a value: its **last expression**,
written without a semicolon. `return` exists too, but you rarely need it.

## Strings you own

`&str` is a borrowed view of text; `String` is text you own. The
`format!` macro builds a new `String` from pieces:

```rust
let who = "world";
let line = format!("Hi, {who}!");
```

## `if` is an expression

Because blocks have values, `if … else …` can produce a value directly:

```rust
let sign = if n < 0 { "negative" } else { "positive" };
```

**Your task:** open `src/basics.rs` and replace each `TODO` so the
functions do what their comments say. Click **Check** to run the tests.
