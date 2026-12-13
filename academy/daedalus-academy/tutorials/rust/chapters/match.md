# Pattern Matching

`match` compares a value against a series of *patterns* and runs the code of the first one that matches. The compiler checks that the patterns cover **every** possible value.

```rust run
fn describe(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 | 2 | 3 => "small",
        4..=9 => "medium",
        _ if n < 0 => "negative",
        _ => "large",
    }
}

fn main() {
    for n in [0, 2, 7, -4, 100] {
        println!("{n}: {}", describe(n));
    }
}
```

```output
0: zero
2: small
7: medium
-4: negative
100: large
```

- `|` matches any of several patterns.
- `4..=9` matches a range.
- `_` matches anything.
- `if` after a pattern adds a *guard* condition.

## Destructuring

Patterns can take apart tuples, structs and enums, binding their parts to names:

```rust run
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let pair = (3, -3);
    match pair {
        (0, y) => println!("on the y axis at {y}"),
        (x, y) if x == -y => println!("on the diagonal: {x}, {y}"),
        _ => println!("somewhere else"),
    }

    let p = Point { x: 0, y: 5 };
    match p {
        Point { x: 0, y } => println!("x is zero, y = {y}"),
        Point { x, .. } => println!("x = {x}"),
    }
}
```

```output
on the diagonal: 3, -3
x is zero, y = 5
```

`..` ignores the remaining fields.

## Matching enums

```rust run
enum Command {
    Move { x: i32, y: i32 },
    Say(String),
    Quit,
}

fn run(c: &Command) {
    match c {
        Command::Move { x, y } => println!("move to {x},{y}"),
        Command::Say(text) => println!("say {text:?}"),
        Command::Quit => println!("quit"),
    }
}

fn main() {
    run(&Command::Move { x: 1, y: 2 });
    run(&Command::Say(String::from("hi")));
    run(&Command::Quit);
}
```

```output
move to 1,2
say "hi"
quit
```

Remove one arm and the program no longer compiles: *non-exhaustive patterns*. This is one of Rust's best safety features.

## match is an expression

```rust run
fn main() {
    let grade = 87;
    let letter = match grade {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        _ => 'F',
    };
    println!("{letter}");
}
```

```output
B
```

## if let and let else

When you care about only one pattern, `if let` is shorter than a full `match`. `let ... else` binds a pattern or leaves the function:

```rust run
fn parse_age(text: &str) -> u32 {
    let Ok(age) = text.parse::<u32>() else {
        return 0;
    };
    age
}

fn main() {
    let maybe = Some("value");
    if let Some(v) = maybe {
        println!("got {v}");
    }

    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();

    println!("{} {}", parse_age("31"), parse_age("abc"));
}
```

```output
got value
3 2 1 
31 0
```

## Binding with @

```rust run
fn main() {
    let n = 15;
    match n {
        small @ 1..=9 => println!("{small} is a digit"),
        big @ 10..=99 => println!("{big} has two digits"),
        _ => println!("other"),
    }
}
```

```output
15 has two digits
```

```quiz
? What does the compiler do if a `match` does not cover every possible value?
- Adds a default arm that does nothing
* Refuses to compile the program
- Panics when an unmatched value appears

? Which pattern matches any value?
* _
- *
- ..

? When is `if let` a better choice than `match`?
* When only one pattern is interesting
- When there are many patterns
- Never; it is deprecated
```
