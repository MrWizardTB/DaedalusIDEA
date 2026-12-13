# Variables and Mutability

Variables are created with `let`. By default a Rust variable is **immutable**: once it has a value, that value cannot change. This makes code easier to reason about, and the compiler tells you when you try.

```rust run
fn main() {
    let x = 5;
    println!("x is {x}");
}
```

```output
x is 5
```

Uncommenting a line like `x = 6;` in the program above would fail to compile with *cannot assign twice to immutable variable*.

## mut

Add `mut` when a variable needs to change:

```rust run
fn main() {
    let mut count = 0;
    count += 1;
    count += 1;
    println!("count is {count}");
}
```

```output
count is 2
```

## Type annotations

Rust is *statically typed*: every variable has one type, known at compile time. Usually the compiler infers it, but you can write it after a colon:

```rust run
fn main() {
    let a = 10;          // inferred as i32
    let b: f64 = 2.5;    // written explicitly
    let c: u8 = 255;
    println!("{a} {b} {c}");
}
```

```output
10 2.5 255
```

## Shadowing

You can declare a **new** variable with the same name as an earlier one. The new one *shadows* the old. Unlike `mut`, shadowing can even change the type:

```rust run
fn main() {
    let input = "42";
    let input: i32 = input.parse().unwrap();
    let input = input * 2;
    println!("{input}");

    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces} spaces");
}
```

```output
84
3 spaces
```

## Constants

Constants are always immutable, must have a type, and are written in `UPPER_SNAKE_CASE`. They can be declared outside functions:

```rust run
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    let hours = 3;
    println!("{} seconds", hours * SECONDS_PER_HOUR);
}
```

```output
10800 seconds
```

The **Constants** chapter covers `const`, `static` and values computed at compile time.

## Scope

A variable lives until the end of the block `{ }` it was declared in:

```rust run
fn main() {
    let outer = 1;
    {
        let inner = 2;
        println!("inside: {outer} {inner}");
    }
    println!("outside: {outer}");
}
```

```output
inside: 1 2
outside: 1
```

```quiz
? What happens when you assign to a variable declared with `let x = 1;`?
- It works; variables are mutable by default
* It is a compile error; the variable is immutable
- It panics at run time

? Which is a difference between shadowing and `mut`?
* Shadowing creates a new variable and may change its type
- `mut` can change the type, shadowing cannot
- There is no difference

? Which declaration is a valid constant?
- const max = 10;
* const MAX: u32 = 10;
- let const MAX = 10;
> Constants need a type annotation.
```
