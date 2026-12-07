# Control Flow

Rust has `if` for decisions and three loops: `loop`, `while` and `for`.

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

## loop

`loop` repeats forever until `break`. `break` can return a value from the loop:

```rust run
fn main() {
    let mut n = 1;
    let first_big_square = loop {
        if n * n > 50 {
            break n * n;
        }
        n += 1;
    };
    println!("{first_big_square}");
}
```

```output
64
```

## while

```rust run
fn main() {
    let mut countdown = 3;
    while countdown > 0 {
        println!("{countdown}...");
        countdown -= 1;
    }
    println!("liftoff!");
}
```

```output
3...
2...
1...
liftoff!
```

## for and ranges

`for` loops over anything iterable. Ranges are written `a..b` (excluding `b`) or `a..=b` (including it):

```rust run
fn main() {
    for i in 1..4 {
        print!("{i} ");
    }
    println!();
    for i in (1..=10).step_by(3) {
        print!("{i} ");
    }
    println!();
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!();
    for (i, c) in "abc".chars().enumerate() {
        print!("{i}:{c} ");
    }
    println!();
}
```

```output
1 2 3 
1 4 7 10 
3 2 1 
0:a 1:b 2:c 
```

`for` is the loop you will use most: it cannot read past the end of a collection.

## break, continue and labels

`continue` skips to the next round. With nested loops, a *label* says which loop to break:

```rust run
fn main() {
    'outer: for x in 1..=3 {
        for y in 1..=3 {
            if y == 2 {
                continue;
            }
            if x == 3 {
                break 'outer;
            }
            println!("({x}, {y})");
        }
    }
}
```

```output
(1, 1)
(1, 3)
(2, 1)
(2, 3)
```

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

? How many times does `for i in 0..5` loop?
* 5
- 6
- 4

? Which loop can return a value with `break value`?
* loop
- while
- for
```
