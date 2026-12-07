# Error Handling

Rust divides errors into two kinds:

- **Unrecoverable** errors are bugs. The program stops with a *panic*.
- **Recoverable** errors, like a missing file or bad input, are returned as values of type `Result<T, E>`, and the caller decides what to do.

## panic!

```rust run
fn main() {
    let v = vec![1, 2, 3];
    println!("before");
    let x = v[99];   // index out of bounds: panics
    println!("never printed {x}");
}
```

A panic prints a message with the file and line, then exits. Use panics for situations that should be impossible, not for expected failures.

## Result

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

```rust run
fn parse_percent(text: &str) -> Result<u8, String> {
    let n: u8 = text
        .trim()
        .parse()
        .map_err(|_| format!("{text:?} is not a number"))?;
    if n > 100 {
        return Err(format!("{n} is more than 100"));
    }
    Ok(n)
}

fn main() {
    for input in ["42", "250", "abc"] {
        match parse_percent(input) {
            Ok(p) => println!("{p}%"),
            Err(e) => println!("error: {e}"),
        }
    }
}
```

```output
42%
error: 250 is more than 100
error: "abc" is not a number
```

## The ? operator

`?` after a `Result` means: if it is `Ok`, take the value; if it is `Err`, **return the error** from the current function. It makes error handling short without hiding it:

```rust run
use std::num::ParseIntError;

fn sum_of(a: &str, b: &str) -> Result<i32, ParseIntError> {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    Ok(x + y)
}

fn main() {
    println!("{:?}", sum_of("4", "5"));
    println!("{:?}", sum_of("4", "five").is_err());
}
```

```output
Ok(9)
true
```

`?` also works on `Option` inside functions that return `Option`.

## Useful Result methods

```rust run
fn main() {
    let good: Result<i32, String> = Ok(3);
    let bad: Result<i32, String> = Err("boom".into());

    println!("{}", good.clone().unwrap_or(0));
    println!("{}", bad.clone().unwrap_or(0));
    println!("{:?}", good.clone().map(|n| n * 2));
    println!("{}", bad.is_err());
    println!("{:?}", bad.ok());
}
```

```output
3
0
Ok(6)
true
None
```

`unwrap()` and `expect("message")` return the value or panic. They are fine in quick experiments and tests; in real code handle the error or pass it on with `?`.

## Your own error type

An enum is a natural error type: one variant per kind of failure.

```rust run
use std::fmt;

#[derive(Debug)]
enum BankError {
    Insufficient { needed: u64, available: u64 },
    AccountLocked,
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            BankError::Insufficient { needed, available } => {
                write!(f, "need {needed}, have {available}")
            }
            BankError::AccountLocked => write!(f, "account is locked"),
        }
    }
}

fn withdraw(balance: u64, amount: u64, locked: bool) -> Result<u64, BankError> {
    if locked {
        return Err(BankError::AccountLocked);
    }
    if amount > balance {
        return Err(BankError::Insufficient { needed: amount, available: balance });
    }
    Ok(balance - amount)
}

fn main() {
    println!("{:?}", withdraw(100, 30, false).unwrap());
    if let Err(e) = withdraw(100, 300, false) {
        println!("declined: {e}");
    }
    if let Err(e) = withdraw(100, 1, true) {
        println!("declined: {e}");
    }
}
```

```output
70
declined: need 300, have 100
declined: account is locked
```

## main can return a Result

```rust run
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "123".parse()?;
    println!("parsed {n}");
    Ok(())
}
```

```output
parsed 123
```

If `main` returns an `Err`, the program prints it and exits with a failure code.

```quiz
? What does `?` do when the Result is an Err?
- Panics
* Returns the error from the current function
- Replaces it with a default value

? Which type should a function return when it can fail in an expected way?
- It should panic
* Result<T, E>
- Option<String>

? When is a panic appropriate?
* For bugs and situations that should be impossible
- For a file that might not exist
- For invalid user input
```
