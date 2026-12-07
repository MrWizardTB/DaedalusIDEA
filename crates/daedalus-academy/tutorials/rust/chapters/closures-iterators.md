# Closures and Iterators

Closures are anonymous functions that can capture values from their surroundings. Iterators produce a sequence of values. Together they let you process data in a clear, chainable style that compiles to fast loops.

## Closures

A closure is written `|parameters| expression`:

```rust run
fn main() {
    let add = |a: i32, b: i32| a + b;
    let square = |x: i32| x * x;
    println!("{} {}", add(2, 3), square(9));

    let bonus = 10;
    let with_bonus = |score: i32| score + bonus;   // captures `bonus`
    println!("{}", with_bonus(85));
}
```

```output
5 81
95
```

## Capturing by reference, mutably, or by move

```rust run
fn main() {
    let mut count = 0;
    let mut tick = || count += 1;   // borrows `count` mutably
    tick();
    tick();
    println!("{count}");

    let name = String::from("ferris");
    let greet = move || format!("hi {name}");   // takes ownership of `name`
    println!("{}", greet());
}
```

```output
2
hi ferris
```

`move` is required when the closure must outlive the current scope, for example when it is sent to another thread.

## Passing closures to functions

```rust run
fn apply_twice<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(f(x))
}

fn main() {
    println!("{}", apply_twice(|n| n * 3, 2));
    let mut names = vec!["Zoe", "al", "Bob"];
    names.sort_by_key(|s| s.to_lowercase());
    println!("{:?}", names);
}
```

```output
18
["al", "Bob", "Zoe"]
```

## Iterators

Any collection gives an iterator with `.iter()` (borrowing), `.iter_mut()` (mutable) or `.into_iter()` (consuming). *Adapters* like `map` and `filter` transform an iterator; *consumers* like `sum`, `count` and `collect` produce a result.

```rust run
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let evens_squared: Vec<i32> = numbers
        .iter()
        .filter(|&&n| n % 2 == 0)
        .map(|&n| n * n)
        .collect();
    println!("{:?}", evens_squared);

    let total: i32 = numbers.iter().sum();
    let count = numbers.iter().filter(|&&n| n > 2).count();
    println!("{total} {count}");
}
```

```output
[4, 16, 36]
21 4
```

Iterators are *lazy*: nothing happens until a consumer like `collect` asks for values.

## Useful iterator methods

```rust run
fn main() {
    let words = ["apple", "bob", "kayak", "rust"];

    println!("{:?}", words.iter().position(|w| w.starts_with('k')));
    println!("{}", words.iter().any(|w| w.len() > 4));
    println!("{}", words.iter().all(|w| w.is_ascii()));
    println!("{:?}", words.iter().max_by_key(|w| w.len()));

    let palindromes: Vec<&&str> = words
        .iter()
        .filter(|w| w.chars().eq(w.chars().rev()))
        .collect();
    println!("{:?}", palindromes);

    let numbered: Vec<String> = words
        .iter()
        .enumerate()
        .skip(1)
        .take(2)
        .map(|(i, w)| format!("{i}:{w}"))
        .collect();
    println!("{:?}", numbered);

    let product = (1..=5).fold(1, |acc, n| acc * n);
    println!("{product}");

    let pairs: Vec<(i32, char)> = (1..=3).zip("abc".chars()).collect();
    println!("{:?}", pairs);
}
```

```output
Some(2)
true
true
Some("kayak")
["bob", "kayak"]
["1:bob", "2:kayak"]
120
[(1, 'a'), (2, 'b'), (3, 'c')]
```

`max_by_key` returns the **last** maximum when there is a tie: "apple" and "kayak" both have five letters, so it returns "kayak".

## Your own iterator

Implement the `Iterator` trait's `next` method, and every adapter comes for free:

```rust run
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0 + 1)
        }
    }
}

fn main() {
    let v: Vec<u32> = Countdown(5).collect();
    println!("{:?}", v);
    println!("{}", Countdown(4).map(|n| n * 10).sum::<u32>());
}
```

```output
[5, 4, 3, 2, 1]
100
```

```quiz
? What does `move` before a closure do?
* Makes the closure take ownership of the values it captures
- Moves the closure to another thread
- Makes the closure run immediately

? When does `numbers.iter().map(|n| n * 2)` do its work?
- Immediately
* Only when a consumer such as `collect` or `sum` asks for values

? Which method turns an iterator into a Vec?
- to_vec_iter
* collect
- gather
```
