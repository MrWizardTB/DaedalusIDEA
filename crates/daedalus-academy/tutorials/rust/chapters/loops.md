# Loops

A loop runs the same code more than once. Rust has three: `loop`, `while` and `for`.

## loop

`loop` repeats forever, until a `break`. A `break` can also hand back a value:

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

`while` checks a condition before every round:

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

## for

`for` walks through anything you can iterate: a range, an array, a vector. It is the loop you will use most, because it cannot run past the end.

```rust run
fn main() {
    for i in 1..4 {
        print!("{i} ");
    }
    println!();
    for i in 1..=4 {
        print!("{i} ");
    }
    println!();
    for i in (1..=3).rev() {
        print!("{i} ");
    }
    println!();
    for i in (0..10).step_by(3) {
        print!("{i} ");
    }
    println!();
}
```

```output
1 2 3 
1 2 3 4 
3 2 1 
0 3 6 9 
```

`a..b` stops before `b`; `a..=b` includes it.

Over a collection, `enumerate` gives the position too:

```rust run
fn main() {
    let colours = ["red", "green", "blue"];
    for (i, c) in colours.iter().enumerate() {
        println!("{i}: {c}");
    }
}
```

```output
0: red
1: green
2: blue
```

## break and continue

`continue` skips to the next round; `break` leaves the loop:

```rust run
fn main() {
    for n in 1..=10 {
        if n % 2 == 0 {
            continue;
        }
        if n > 7 {
            break;
        }
        print!("{n} ");
    }
    println!();
}
```

```output
1 3 5 7 
```

## Labels for nested loops

A label (a name starting with `'`) lets `break` leave an outer loop:

```rust run
fn main() {
    'search: for row in 0..5 {
        for col in 0..5 {
            if row * col == 6 {
                println!("found at row {row}, col {col}");
                break 'search;
            }
        }
    }
}
```

```output
found at row 2, col 3
```

## Practice: a multiplication table

```rust run
fn main() {
    for row in 1..=4 {
        for col in 1..=4 {
            print!("{:4}", row * col);
        }
        println!();
    }
}
```

```output
   1   2   3   4
   2   4   6   8
   3   6   9  12
   4   8  12  16
```

```quiz
? How many times does `for i in 0..5` run?
* 5
- 6
- 4

? Which loop can return a value with `break value`?
* loop
- while
- for

? What does `continue` do?
- Leaves the loop
* Skips to the next round
- Restarts the loop from the beginning
```
