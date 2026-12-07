# Enums and Option

An *enum* is a type that is exactly one of several *variants*. Rust enums are powerful: each variant can carry its own data.

```rust run
#[derive(Debug)]
enum Direction {
    North,
    East,
    South,
    West,
}

fn turn_right(d: Direction) -> Direction {
    match d {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    }
}

fn main() {
    let d = turn_right(Direction::West);
    println!("{:?}", d);
}
```

```output
North
```

## Variants with data

```rust run
enum Shape {
    Circle { radius: f64 },
    Rectangle { w: f64, h: f64 },
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle { radius } => 3.14159 * radius * radius,
            Shape::Rectangle { w, h } => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

fn main() {
    let shapes = [
        Shape::Circle { radius: 1.0 },
        Shape::Rectangle { w: 2.0, h: 3.0 },
        Shape::Triangle(3.0, 4.0, 5.0),
    ];
    for s in &shapes {
        println!("{:.2}", s.area());
    }
}
```

```output
3.14
6.00
6.00
```

## Option: a value or nothing

Rust has no `null`. A value that might be missing has the type `Option<T>`, an enum from the standard library:

```rust
enum Option<T> {
    Some(T),
    None,
}
```

The compiler makes you handle the `None` case before you can use the value, so "null pointer" crashes cannot happen.

```rust run
fn find_index(items: &[&str], target: &str) -> Option<usize> {
    for (i, item) in items.iter().enumerate() {
        if *item == target {
            return Some(i);
        }
    }
    None
}

fn main() {
    let fruits = ["apple", "pear", "plum"];
    match find_index(&fruits, "pear") {
        Some(i) => println!("found at {i}"),
        None => println!("not found"),
    }
    println!("{:?}", find_index(&fruits, "kiwi"));
}
```

```output
found at 1
None
```

## Working with Option

```rust run
fn main() {
    let some = Some(5);
    let none: Option<i32> = None;

    println!("{}", some.unwrap_or(0));
    println!("{}", none.unwrap_or(0));
    println!("{:?}", some.map(|n| n * 10));
    println!("{}", some.is_some());

    if let Some(n) = some {
        println!("got {n}");
    }

    let first = vec![3, 1, 4].first().copied();
    println!("{:?}", first);
}
```

```output
5
0
Some(50)
true
got 5
Some(3)
```

`unwrap()` returns the value or **panics** on `None`; prefer `unwrap_or`, `if let` or `match` in real code.

```quiz
? What does Rust use instead of null?
- 0
* Option<T>
- An empty struct

? What does `None.unwrap_or(7)` return?
- None
* 7
- It panics

? Can an enum variant hold data?
* Yes, like `Circle { radius: f64 }`
- No, variants are only names
```
