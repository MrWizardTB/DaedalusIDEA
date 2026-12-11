# Rust Quick Guide

The whole tutorial on one page, for when you need a reminder. Each part links back to its chapter in the list on the left.

## Variables and types

```rust
let x = 5;                 // immutable
let mut y = 1;             // mutable
const LIMIT: u32 = 100;    // constant, type required
let t: (i32, &str) = (1, "a");
let a: [u8; 3] = [1, 2, 3];
let s: String = String::from("hi");
let r: &str = "hi";
```

Integers `i8`…`i128`, `u8`…`u128`, `isize`, `usize`; floats `f32`, `f64`; `bool`; `char`.

## Control flow

```rust
if n > 0 { .. } else if n < 0 { .. } else { .. }
let kind = if n % 2 == 0 { "even" } else { "odd" };
match n { 0 => .., 1..=9 => .., _ => .. }
loop { break value; }
while cond { .. }
for i in 0..10 { .. }      // 0 to 9
for x in &items { .. }
```

## Functions and closures

```rust
fn add(a: i32, b: i32) -> i32 { a + b }   // last expression is returned
let double = |x: i32| x * 2;
```

## Ownership in three rules

1. Every value has one owner.
2. Assigning or passing a `String`, `Vec` or other heap value *moves* it; the old name can no longer be used.
3. `&value` borrows to read; `&mut value` borrows to change. Many `&` or one `&mut`, never both at once.

## Structs, enums and traits

```rust
struct Point { x: f64, y: f64 }
impl Point { fn len(&self) -> f64 { (self.x * self.x + self.y * self.y).sqrt() } }
enum Shape { Circle(f64), Square(f64) }
trait Area { fn area(&self) -> f64; }
```

## Errors

```rust
Option<T>: Some(v) | None
Result<T, E>: Ok(v) | Err(e)
let v = maybe?;            // return early on None / Err
let v = maybe.unwrap_or(0);
```

## Collections

```rust
let mut v = vec![1, 2, 3]; v.push(4);
let mut m = HashMap::new(); m.insert("k", 1);
let evens: Vec<i32> = v.iter().filter(|x| *x % 2 == 0).cloned().collect();
```

## All together

```rust run
use std::collections::HashMap;

#[derive(Debug)]
enum Grade {
    Pass(u32),
    Fail,
}

fn grade(score: u32) -> Grade {
    if score >= 50 { Grade::Pass(score) } else { Grade::Fail }
}

fn main() {
    let scores = [("ana", 72), ("ben", 41), ("cai", 90)];
    let mut passed: HashMap<&str, u32> = HashMap::new();
    for (name, score) in scores {
        match grade(score) {
            Grade::Pass(s) => {
                passed.insert(name, s);
            }
            Grade::Fail => println!("{name} needs another try"),
        }
    }
    let mut names: Vec<_> = passed.keys().copied().collect();
    names.sort();
    println!("passed: {}", names.join(", "));
    let best = passed.values().max().unwrap_or(&0);
    println!("best score: {best}");
}
```

```output
ben needs another try
passed: ana, cai
best score: 90
```

## Cargo

`cargo new app` · `cargo run` · `cargo check` · `cargo test` · `cargo add crate` · `cargo build --release` · `cargo fmt` · `cargo clippy`

```quiz
? Which declaration needs its type written out?
- let
* const
- let mut

? How many `&mut` borrows of one value may exist at the same time?
* One
- Two
- Any number
```
