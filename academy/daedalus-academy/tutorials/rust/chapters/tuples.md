# Tuples

A tuple groups a fixed number of values, which can have **different types**, into one value. Its type lists each part: `(i32, f64, &str)`.

## Creating and reading

Read a part with a dot and its position, counting from 0:

```rust run
fn main() {
    let person: (&str, u32, f64) = ("Mia", 31, 1.68);
    println!("name: {}", person.0);
    println!("age: {}", person.1);
    println!("height: {} m", person.2);
    println!("{person:?}");
}
```

```output
name: Mia
age: 31
height: 1.68 m
("Mia", 31, 1.68)
```

## Destructuring

A `let` with a pattern unpacks every part into its own variable. Use `_` for parts you do not need:

```rust run
fn main() {
    let point = (3, -2, 7);
    let (x, y, z) = point;
    println!("x={x} y={y} z={z}");

    let (first, _, last) = point;
    println!("{first} and {last}");
}
```

```output
x=3 y=-2 z=7
3 and 7
```

## Returning several values

A function returns one value, but that value can be a tuple:

```rust run
fn min_max(numbers: &[i32]) -> (i32, i32) {
    let mut lo = numbers[0];
    let mut hi = numbers[0];
    for &n in numbers {
        if n < lo {
            lo = n;
        }
        if n > hi {
            hi = n;
        }
    }
    (lo, hi)
}

fn main() {
    let (lo, hi) = min_max(&[4, 9, -1, 12, 3]);
    println!("smallest {lo}, largest {hi}");
}
```

```output
smallest -1, largest 12
```

## Changing a tuple

A `mut` tuple can have its parts replaced, but each part keeps its type and the tuple keeps its length:

```rust run
fn main() {
    let mut score = ("Team A", 0);
    score.1 += 3;
    score.1 += 2;
    println!("{} has {} points", score.0, score.1);
}
```

```output
Team A has 5 points
```

## The unit type

The empty tuple `()` is called *unit*. It is what a function returns when it returns nothing, such as `main`.

When the parts have meanings worth naming, a struct is clearer than a tuple; tuples are best for small, short-lived groups.

```quiz
? How do you read the second part of tuple `t`?
- t[1]
* t.1
- t.second()

? Can one tuple hold an i32 and a &str?
* Yes
- No, all parts need the same type

? What is `()` called?
- null
* unit
- void
```
