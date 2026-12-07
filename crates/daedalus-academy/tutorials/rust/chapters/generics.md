# Generics

Generics let you write one function or type that works for many types, without repeating code. The type is a parameter, conventionally named `T`.

## Generic functions

```rust run
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    let mut best = items[0];
    for &item in items {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 2]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&['x', 'b', 'q']));
}
```

```output
9
1.5
x
```

`T: PartialOrd + Copy` is a *trait bound*: `largest` works for any type that can be compared with `>` and copied. Without the bound the compiler would not know that `>` exists for `T`.

## Generic structs

```rust run
#[derive(Debug)]
struct Pair<T> {
    first: T,
    second: T,
}

impl<T: PartialOrd + std::fmt::Display> Pair<T> {
    fn larger(&self) -> &T {
        if self.first > self.second { &self.first } else { &self.second }
    }
}

fn main() {
    let p = Pair { first: 4, second: 11 };
    let q = Pair { first: "pear", second: "apple" };
    println!("{} {}", p.larger(), q.larger());
    println!("{:?}", p);
}
```

```output
11 pear
Pair { first: 4, second: 11 }
```

## Several type parameters

```rust run
#[derive(Debug)]
struct KeyValue<K, V> {
    key: K,
    value: V,
}

fn main() {
    let a = KeyValue { key: "id", value: 7 };
    let b = KeyValue { key: 1, value: vec![true, false] };
    println!("{:?}\n{:?}", a, b);
    println!("{} = {}, {} has {} values", a.key, a.value, b.key, b.value.len());
}
```

```output
KeyValue { key: "id", value: 7 }
KeyValue { key: 1, value: [true, false] }
id = 7, 1 has 2 values
```

## where clauses

Long bounds read better in a `where` clause:

```rust run
use std::fmt::Display;

fn show_all<T>(items: &[T]) -> String
where
    T: Display,
{
    items.iter().map(|i| format!("<{i}>")).collect::<Vec<_>>().join(" ")
}

fn main() {
    println!("{}", show_all(&[1, 2, 3]));
    println!("{}", show_all(&["a", "b"]));
}
```

```output
<1> <2> <3>
<a> <b>
```

## Generics cost nothing at run time

The compiler generates a specialised copy of a generic function for each type it is used with (*monomorphisation*). Generic code is as fast as code written by hand for each type.

You have already used many generic types: `Vec<T>`, `Option<T>`, `Result<T, E>` and `HashMap<K, V>`.

```quiz
? What does the bound in `fn f<T: Display>(x: T)` mean?
* `f` accepts any type that implements Display
- T must be the type Display
- f returns a Display

? Do generics slow programs down at run time?
- Yes, every call checks the type
* No, the compiler makes a specialised copy per type

? Which of these is a generic type from the standard library?
- i32
* Vec<T>
- str
```
