# Traits

A *trait* defines behaviour that types can share: a set of methods a type promises to provide. Traits are similar to interfaces in other languages.

## Defining and implementing a trait

```rust run
trait Describe {
    fn describe(&self) -> String;
}

struct Dog {
    name: String,
}

struct Robot {
    model: u32,
}

impl Describe for Dog {
    fn describe(&self) -> String {
        format!("a dog called {}", self.name)
    }
}

impl Describe for Robot {
    fn describe(&self) -> String {
        format!("robot model {}", self.model)
    }
}

fn main() {
    let d = Dog { name: String::from("Rex") };
    let r = Robot { model: 9000 };
    println!("{}", d.describe());
    println!("{}", r.describe());
}
```

```output
a dog called Rex
robot model 9000
```

## Default methods

A trait can provide a default implementation that types may keep or override:

```rust run
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct English;
struct Pirate;

impl Greet for English {
    fn name(&self) -> String {
        "friend".into()
    }
}

impl Greet for Pirate {
    fn name(&self) -> String {
        "matey".into()
    }
    fn greet(&self) -> String {
        format!("Ahoy, {}!", self.name())
    }
}

fn main() {
    println!("{}", English.greet());
    println!("{}", Pirate.greet());
}
```

```output
Hello, friend!
Ahoy, matey!
```

## Traits as parameters

```rust run
use std::fmt::Display;

fn announce(item: &impl Display) {
    println!("*** {item} ***");
}

fn main() {
    announce(&42);
    announce(&"news");
}
```

```output
*** 42 ***
*** news ***
```

`&impl Display` is short for a generic parameter with a `Display` bound.

## Trait objects: dyn Trait

To store **different** types in one collection, use a trait object, `Box<dyn Trait>`. The right method is chosen at run time:

```rust run
trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> &str;
}

struct Square(f64);
struct Circle(f64);

impl Shape for Square {
    fn area(&self) -> f64 { self.0 * self.0 }
    fn name(&self) -> &str { "square" }
}

impl Shape for Circle {
    fn area(&self) -> f64 { 3.14159 * self.0 * self.0 }
    fn name(&self) -> &str { "circle" }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Square(2.0)), Box::new(Circle(1.0))];
    for s in &shapes {
        println!("{} {:.2}", s.name(), s.area());
    }
    let total: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("total {total:.2}");
}
```

```output
square 4.00
circle 3.14
total 7.14
```

## Implementing standard traits

Implementing standard library traits makes your types work with the language:

```rust run
use std::fmt;
use std::ops::Add;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money {
    cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "${}.{:02}", self.cents / 100, self.cents % 100)
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money { cents: self.cents + other.cents }
    }
}

fn main() {
    let a = Money { cents: 1250 };
    let b = Money { cents: 399 };
    println!("{}", a + b);
    println!("{:?}", a);
}
```

```output
$16.49
Money { cents: 1250 }
```

| Trait | Gives you |
|---|---|
| `Display` | `{}` formatting and `.to_string()` |
| `Debug` | `{:?}` formatting (usually derived) |
| `Clone`, `Copy` | Duplicating values |
| `PartialEq`, `Eq` | `==` and `!=` |
| `PartialOrd`, `Ord` | `<`, `>`, sorting |
| `Default` | `Type::default()` |
| `From` / `Into` | Conversions |
| `Iterator` | `for` loops and iterator methods |

```quiz
? What does a trait describe?
* Behaviour (methods) that types can implement
- The memory layout of a struct
- A kind of loop

? How do you store values of different types that share a trait in one Vec?
- Vec<impl Trait>
* Vec<Box<dyn Trait>>
- Vec<Trait>

? Which trait must a type implement to be printed with `{}`?
- Debug
* Display
- Print
```
