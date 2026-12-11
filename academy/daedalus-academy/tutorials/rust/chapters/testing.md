# Writing Tests

Rust has testing built in. A test is a function marked `#[test]`; `cargo test` finds and runs them all, and reports which ones failed.

## A first test

Tests usually live in a `tests` module at the bottom of the file they test:

```rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn handles_negatives() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`#[cfg(test)]` means the module is compiled only for tests. Running `cargo test` prints:

```text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::handles_negatives ... ok

test result: ok. 2 passed; 0 failed
```

## Assertion macros

| Macro | Checks |
|---|---|
| `assert!(cond)` | `cond` is true |
| `assert_eq!(a, b)` | `a == b`, printing both on failure |
| `assert_ne!(a, b)` | `a != b` |

Each accepts an optional message: `assert!(x > 0, "x was {x}")`. The same macros work in ordinary programs, which lets you try them here:

```rust run
fn slugify(title: &str) -> String {
    title
        .split_whitespace()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join("-")
}

fn main() {
    assert_eq!(slugify("Hello World"), "hello-world");
    assert_eq!(slugify("  Many   Spaces "), "many-spaces");
    assert!(slugify("").is_empty());
    println!("all assertions passed");
}
```

```output
all assertions passed
```

Change an expected value and run it again to see what a failed assertion looks like.

## Testing errors and panics

```rust
#[test]
#[should_panic(expected = "divide by zero")]
fn panics_on_zero() {
    divide(1, 0);
}

#[test]
fn parse_works() -> Result<(), std::num::ParseIntError> {
    let n: i32 = "42".parse()?;
    assert_eq!(n, 42);
    Ok(())
}
```

A test that returns `Result` fails when it returns `Err`, so `?` can be used inside it.

## Running a subset

```bash
cargo test                 # everything
cargo test parse           # only tests whose name contains "parse"
cargo test -- --nocapture  # show println! output from passing tests
```

## Integration tests and doc tests

- Files in the `tests/` folder are **integration tests**: they use your crate from the outside, like a user would.
- Code blocks in `///` documentation comments are **doc tests**: `cargo test` compiles and runs them, so examples in the docs never go stale.

```rust
/// Adds one.
///
/// ```
/// assert_eq!(my_crate::add_one(1), 2);
/// ```
pub fn add_one(n: i32) -> i32 {
    n + 1
}
```

```quiz
? Which attribute marks a function as a test?
- #[check]
* #[test]
- #[cfg(test)]

? What does `#[cfg(test)]` on a module do?
* Compiles it only when running tests
- Runs the module's tests at start-up
- Marks every function in it as a test

? Which macro prints both values when the check fails?
- assert!
* assert_eq!
```
