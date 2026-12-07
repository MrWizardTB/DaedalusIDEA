# Input and Output

A program talks to the person running it through three streams:

- **standard output** (stdout): normal results, written with `print!` and `println!`;
- **standard error** (stderr): warnings and errors, written with `eprint!` and `eprintln!`;
- **standard input** (stdin): what the person types, read through `std::io::stdin()`.

## Writing output

`println!` adds a line break, `print!` does not. Both take a format string with `{}` holes:

```rust run
fn main() {
    let item = "coffee";
    let price = 3.5;
    print!("One {item} ");
    println!("costs {price:.2} euros.");
    println!("{:>8}|{:<8}|{:^8}|", "right", "left", "mid");
    println!("{:08.3}", 3.14159);
}
```

```output
One coffee costs 3.50 euros.
   right|left    |  mid   |
0003.142
```

`{:?}` prints a value for debugging (lists, tuples, `Option`s); `{:#?}` spreads it over several lines.

## Errors go to stderr

Messages printed with `eprintln!` are kept apart from the results, so `program > results.txt` still shows the errors on screen:

```rust run
fn main() {
    println!("result: 42");
    eprintln!("warning: this line goes to standard error");
}
```

```output
result: 42
```

The **Run** window shows both streams; the output above shows stdout only.

## Reading a line

`read_line` appends what the person typed, including the final newline, to a `String`. `trim` removes the newline. Use **Run with input** to type something before the program starts; with no input the line is empty:

```rust run
use std::io;

fn main() {
    println!("What is your name?");
    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("could not read input");
    let name = name.trim();
    if name.is_empty() {
        println!("Hello, stranger!");
    } else {
        println!("Hello, {name}!");
    }
}
```

```output
What is your name?
Hello, stranger!
```

## Reading numbers

Everything arrives as text; `parse` turns it into a number and returns a `Result`, because the text may not be a number at all:

```rust run
use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    match line.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("please type a whole number"),
    }
}
```

```output
please type a whole number
```

## Reading every line

`lines()` gives each line of input in turn until the input ends. This program adds up all the numbers it is given:

```rust run
use std::io::{self, BufRead};

fn main() {
    let mut total = 0;
    let mut count = 0;
    for line in io::stdin().lock().lines() {
        let line = line.unwrap();
        if let Ok(n) = line.trim().parse::<i64>() {
            total += n;
            count += 1;
        }
    }
    println!("{count} numbers, total {total}");
}
```

```output
0 numbers, total 0
```

Try it with **Run with input** and a few numbers, one per line.

## Command-line arguments

Words typed after the program name arrive through `std::env::args()`. The first one is the program itself:

```rust run
use std::env;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("no arguments");
    } else {
        println!("arguments: {args:?}");
    }
}
```

```output
no arguments
```

```quiz
? Which macro writes to standard error?
- println!
* eprintln!
- error!

? What does `read_line` keep at the end of the text?
* The newline character
- Nothing
- A zero byte

? Why does `parse::<i32>()` return a Result?
- It is slow
* The text might not be a number
- Numbers can overflow only through Results
```
