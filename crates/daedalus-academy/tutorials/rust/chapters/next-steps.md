# Where to Go Next

You have learned the heart of Rust: ownership and borrowing, structs and enums, pattern matching, error handling, generics, traits, lifetimes, iterators, smart pointers and threads. Here is a small program that uses many of them:

```rust run
use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Category {
    Food,
    Travel,
    Books,
}

struct Expense {
    amount_cents: u64,
    category: Category,
}

struct Report(HashMap<Category, u64>);

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut rows: Vec<_> = self.0.iter().collect();
        rows.sort_by(|a, b| b.1.cmp(a.1));
        for (cat, cents) in rows {
            writeln!(f, "{:<8}{:>4}.{:02}", format!("{cat:?}"), cents / 100, cents % 100)?;
        }
        Ok(())
    }
}

fn parse(line: &str) -> Result<Expense, String> {
    let (amount, cat) = line.split_once(' ').ok_or("missing category")?;
    let amount_cents = (amount.parse::<f64>().map_err(|e| e.to_string())? * 100.0).round() as u64;
    let category = match cat {
        "food" => Category::Food,
        "travel" => Category::Travel,
        "books" => Category::Books,
        other => return Err(format!("unknown category {other}")),
    };
    Ok(Expense { amount_cents, category })
}

fn main() {
    let input = ["12.50 food", "40 travel", "oops", "7.25 food", "19.99 books"];
    let mut totals = HashMap::new();
    for line in input {
        match parse(line) {
            Ok(e) => *totals.entry(e.category).or_insert(0) += e.amount_cents,
            Err(err) => eprintln!("skipping {line:?}: {err}"),
        }
    }
    print!("{}", Report(totals));
}
```

```output
Travel    40.00
Books     19.99
Food      19.75
```

## Practice projects

- **A command-line to-do list** that saves to a file (try the `serde` and `serde_json` crates).
- **A word frequency counter** for a text file.
- **A tiny HTTP server** with `std::net::TcpListener`.
- **A game of life** in the terminal.

## Tools worth knowing

| Tool | Use |
|---|---|
| `cargo clippy` | Hundreds of lints that teach idiomatic Rust |
| `cargo fmt` | Standard formatting |
| `cargo doc --open` | Documentation for your crate and its dependencies |
| `rust-analyzer` | Code completion and navigation in the editor |

## Topics to explore

- **async/await** with an async runtime for network services.
- **Unsafe Rust**, and why it exists, for low-level code.
- **Macros** with `macro_rules!`.
- **WebAssembly**: Rust compiles to the web.

> The Rust community is known for being welcoming. The official book, *The Rust Programming Language*, is free online and goes deeper into every chapter here.

```quiz
? Which tool suggests more idiomatic Rust?
* cargo clippy
- cargo fmt
- cargo build

? What does `cargo doc --open` do?
- Opens the Rust website
* Builds and opens documentation for your crate and its dependencies
- Opens Cargo.toml
```
