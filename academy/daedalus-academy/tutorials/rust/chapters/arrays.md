# Arrays

An array holds a fixed number of values of **one type**, side by side in memory. Its type is written `[type; length]`, and the length can never change. (For a list that grows, use a `Vec`, covered in Collections.)

## Creating arrays

```rust run
fn main() {
    let primes: [u32; 5] = [2, 3, 5, 7, 11];
    let zeros = [0; 4];          // four zeros
    let days = ["Mon", "Tue", "Wed"];

    println!("{primes:?}");
    println!("{zeros:?}");
    println!("{} days", days.len());
}
```

```output
[2, 3, 5, 7, 11]
[0, 0, 0, 0]
3 days
```

## Reading and changing

Index from 0. A `mut` array can have its items replaced:

```rust run
fn main() {
    let mut scores = [70, 85, 90];
    println!("first: {}", scores[0]);
    println!("last: {}", scores[scores.len() - 1]);
    scores[1] = 88;
    println!("{scores:?}");
}
```

```output
first: 70
last: 90
[70, 88, 90]
```

## Safe indexing

Reading past the end stops the program with a panic rather than reading random memory. `get` returns an `Option` instead, so you can handle a missing item:

```rust run
fn main() {
    let a = [10, 20, 30];
    println!("{:?}", a.get(1));
    println!("{:?}", a.get(5));
    match a.get(5) {
        Some(v) => println!("found {v}"),
        None => println!("no item 5"),
    }
}
```

```output
Some(20)
None
no item 5
```

## Looping over an array

```rust run
fn main() {
    let temps = [18.5, 21.0, 19.5, 23.0];
    let mut total = 0.0;
    for t in temps {
        total += t;
    }
    println!("average {:.1}", total / temps.len() as f64);

    for (day, t) in temps.iter().enumerate() {
        if *t > 20.0 {
            println!("day {day} was warm");
        }
    }
}
```

```output
average 20.5
day 1 was warm
day 3 was warm
```

## Handy methods

```rust run
fn main() {
    let mut a = [5, 3, 9, 1, 7];
    println!("contains 9? {}", a.contains(&9));
    println!("max {:?}", a.iter().max());
    println!("sum {}", a.iter().sum::<i32>());
    a.sort();
    println!("{a:?}");
    a.reverse();
    println!("{a:?}");
}
```

```output
contains 9? true
max Some(9)
sum 25
[1, 3, 5, 7, 9]
[9, 7, 5, 3, 1]
```

## Passing arrays to functions

Take a *slice*, `&[T]`, and the function accepts an array of any length (and vectors too):

```rust run
fn total(items: &[i32]) -> i32 {
    items.iter().sum()
}

fn main() {
    let small = [1, 2];
    let big = [1, 2, 3, 4, 5];
    println!("{} {}", total(&small), total(&big));
}
```

```output
3 15
```

## Two dimensions

An array of arrays makes a grid:

```rust run
fn main() {
    let grid = [[1, 2, 3], [4, 5, 6]];
    for row in grid {
        for cell in row {
            print!("{cell} ");
        }
        println!();
    }
    println!("middle of row 2: {}", grid[1][1]);
}
```

```output
1 2 3 
4 5 6 
middle of row 2: 5
```

```quiz
? What is the type of `[0; 4]`?
* [i32; 4]
- Vec<i32>
- [4; i32]

? What happens when you read `a[10]` on a 3-item array?
- You get 0
* The program panics
- You get random memory

? Which parameter type accepts arrays of any length?
- [i32; 0]
* &[i32]
- [i32]
```
