# Structs

A *struct* groups related values under one name, with a named *field* for each value.

```rust run
struct User {
    name: String,
    email: String,
    active: bool,
    logins: u32,
}

fn main() {
    let mut user = User {
        name: String::from("ferris"),
        email: String::from("ferris@example.com"),
        active: true,
        logins: 1,
    };
    user.logins += 1;
    println!("{} <{}> active={} logins={}", user.name, user.email, user.active, user.logins);
}
```

```output
ferris <ferris@example.com> active=true logins=2
```

To change any field, the whole variable must be `mut`.

## Shorthand and update syntax

```rust run
#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn origin_shifted(x: i32) -> Point {
    Point { x, y: 0 }   // field init shorthand: x means x: x
}

fn main() {
    let a = origin_shifted(4);
    let b = Point { y: 7, ..a };   // the rest from a
    println!("{:?} {:?}", a, b);
    println!("b is at ({}, {})", b.x, b.y);
}
```

```output
Point { x: 4, y: 0 } Point { x: 4, y: 7 }
b is at (4, 7)
```

`#[derive(Debug)]` lets a struct be printed with `{:?}`.

## Methods

Methods are defined in an `impl` block. Their first parameter is `self`, `&self` or `&mut self`:

```rust run
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // An associated function (no self): a constructor.
    fn square(size: u32) -> Self {
        Rectangle { width: size, height: size }
    }

    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }
}

fn main() {
    let mut r = Rectangle { width: 3, height: 4 };
    let s = Rectangle::square(2);
    println!("area {}", r.area());
    println!("holds square: {}", r.can_hold(&s));
    r.scale(2);
    println!("{:?}", r);
}
```

```output
area 12
holds square: true
Rectangle { width: 6, height: 8 }
```

| Receiver | Means |
|---|---|
| `&self` | Reads the struct |
| `&mut self` | Changes the struct |
| `self` | Takes ownership (consumes it) |
| none | Associated function, called as `Type::name()` |

## Tuple structs and unit structs

```rust run
struct Meters(f64);
struct Color(u8, u8, u8);

fn main() {
    let d = Meters(42.5);
    let red = Color(255, 0, 0);
    println!("{} m, rgb({}, {}, {})", d.0, red.0, red.1, red.2);
}
```

```output
42.5 m, rgb(255, 0, 0)
```

Wrapping a number in a tuple struct like `Meters` prevents mixing it up with other numbers: the compiler will not let you pass `Meters` where `Seconds` is expected.

## Deriving common traits

```rust run
#[derive(Debug, Clone, PartialEq, Default)]
struct Settings {
    volume: u8,
    muted: bool,
}

fn main() {
    let a = Settings::default();
    let mut b = a.clone();
    b.volume = 7;
    println!("{:?} {}", a, a == b);
}
```

```output
Settings { volume: 0, muted: false } false
```

```quiz
? Which receiver lets a method change the struct's fields?
- &self
* &mut self
- no receiver

? How do you call an associated function `new` on `Point`?
- Point.new()
* Point::new()
- new Point()

? What does `#[derive(Debug)]` allow?
* Printing the value with `{:?}`
- Debugging with breakpoints
- Comparing values with ==
```
