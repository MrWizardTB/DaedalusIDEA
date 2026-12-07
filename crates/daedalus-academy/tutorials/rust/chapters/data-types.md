# Data Types

Every value in Rust has a type. *Scalar* types hold one value; *compound* types group several.

## Integers

| Signed | Unsigned | Size |
|---|---|---|
| `i8` | `u8` | 8 bits |
| `i16` | `u16` | 16 bits |
| `i32` | `u32` | 32 bits (the default for integers) |
| `i64` | `u64` | 64 bits |
| `i128` | `u128` | 128 bits |
| `isize` | `usize` | the size of a pointer; used for indexes and lengths |

```rust run
fn main() {
    let small: u8 = 200;
    let big: i64 = -9_000_000_000;
    let hex = 0xff;
    let bin = 0b1010;
    println!("{small} {big} {hex} {bin}");
    println!("u8 range: {} to {}", u8::MIN, u8::MAX);
}
```

```output
200 -9000000000 255 10
u8 range: 0 to 255
```

In a debug build, arithmetic that overflows its type stops the program with a panic. Methods like `checked_add` and `wrapping_add` make the behaviour explicit:

```rust run
fn main() {
    let x: u8 = 250;
    println!("{:?}", x.checked_add(10));
    println!("{}", x.wrapping_add(10));
    println!("{}", x.saturating_add(10));
}
```

```output
None
4
255
```

## Floating point, booleans and characters

```rust run
fn main() {
    let f = 7.0 / 2.0;     // f64 by default
    let g: f32 = 0.1;
    let done = false;
    let letter = 'R';
    let emoji = '🦀';
    println!("{f} {g} {done} {letter} {emoji}");
    println!("{}", 7 / 2);
    println!("{}", 7 % 2);
}
```

```output
3.5 0.1 false R 🦀
3
1
```

Integer division drops the fraction. A `char` is a Unicode scalar value written in single quotes; strings use double quotes.

## Converting with as

Rust never converts between number types silently. Use `as` (or `from`/`try_from` for checked conversions):

```rust run
fn main() {
    let a: i32 = 10;
    let b: f64 = a as f64 / 4.0;
    let c = 3.99_f64 as i32;
    let d = u8::try_from(300_i32); // 300 does not fit in a u8
    println!("{b} {c} {}", d.is_err());
}
```

```output
2.5 3 true
```

## Tuples

A tuple groups values of different types. Access items with `.0`, `.1`, … or destructure them:

```rust run
fn main() {
    let person: (&str, u32, bool) = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);
    let (name, age, _) = person;
    println!("{name}, {age}");
}
```

```output
Ada is 36
Ada, 36
```

## Arrays

An array has a fixed length and one element type. For a list that can grow, use `Vec` (later chapter).

```rust run
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    let zeros = [0; 5];
    println!("{} {}", days[0], days.len());
    println!("{:?}", zeros);
    for d in days {
        print!("{d} ");
    }
    println!();
}
```

```output
Mon 3
[0, 0, 0, 0, 0]
Mon Tue Wed 
```

Reading past the end of an array, like `days[10]`, panics instead of reading random memory.

The **Tuples** and **Arrays** chapters go into both in depth.

```quiz
? What is the default integer type?
- i64
* i32
- usize

? What is `7 / 2` with integers?
* 3
- 3.5
- 4

? Which type should you use for an index or a length?
- i32
- u8
* usize
```
