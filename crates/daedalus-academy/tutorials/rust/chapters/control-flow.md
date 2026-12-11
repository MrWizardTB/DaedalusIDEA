# Decision Making

A program decides what to do next with `if` and `match`.

## if and else

The condition must be a `bool`; Rust never treats numbers as true or false.

```rust run
fn main() {
    let temperature = 28;
    if temperature > 30 {
        println!("hot");
    } else if temperature > 20 {
        println!("warm");
    } else {
        println!("cold");
    }
}
```

```output
warm
```

Because `if` is an expression, it can produce a value. Both branches must have the same type:

```rust run
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

```output
7 is odd
```

## match

`match` compares a value with several patterns and runs the first one that fits. It must cover every possible value; `_` catches the rest:

```rust run
fn main() {
    let day = 6;
    let name = match day {
        1..=5 => "weekday",
        6 | 7 => "weekend",
        _ => "not a day",
    };
    println!("{name}");
}
```

```output
weekend
```

The **Pattern Matching** chapter shows everything `match` can do.

## A first look at loops

To repeat a decision, put it in a loop. `for n in 1..=15` runs its body once for each number from 1 to 15; the **Loops** chapter covers every kind of loop.

## FizzBuzz

The classic exercise puts it all together:

```rust run
fn main() {
    for n in 1..=15 {
        let text = if n % 15 == 0 {
            "FizzBuzz".to_string()
        } else if n % 3 == 0 {
            "Fizz".to_string()
        } else if n % 5 == 0 {
            "Buzz".to_string()
        } else {
            n.to_string()
        };
        print!("{text} ");
    }
    println!();
}
```

```output
1 2 Fizz 4 Buzz Fizz 7 8 Fizz Buzz 11 Fizz 13 14 FizzBuzz 
```

```quiz
? Does `if 1 { ... }` compile?
- Yes, 1 counts as true
* No, the condition must be a bool

? What does `_` mean in a match?
* Any value not matched above
- An error
- Zero

? Can `if` produce a value, as in `let x = if c { 1 } else { 2 };`?
* Yes, if is an expression
- No, only match can
```
