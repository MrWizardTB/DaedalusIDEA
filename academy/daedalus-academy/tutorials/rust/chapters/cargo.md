# Cargo, the Package Manager

Cargo comes with Rust. It creates projects, builds and runs them, runs their tests, and downloads the libraries they use. A library shared on crates.io is called a **crate**.

## A new project

```bash
cargo new hello_cargo
cd hello_cargo
cargo run
```

This makes a folder with two things in it:

```text
hello_cargo/
├── Cargo.toml      the project's settings
└── src/
    └── main.rs     your program
```

`cargo new --lib name` makes a library instead, with `src/lib.rs`.

## Cargo.toml

```toml
[package]
name = "hello_cargo"
version = "0.1.0"
edition = "2024"

[dependencies]
```

`[package]` describes your project; `[dependencies]` lists the crates it uses.

## Everyday commands

| Command | What it does |
|---|---|
| `cargo build` | compile into `target/debug` |
| `cargo run` | build, then run |
| `cargo check` | check for errors without building, fastest |
| `cargo test` | run the tests |
| `cargo build --release` | optimised build in `target/release` |
| `cargo fmt` | format the code |
| `cargo clippy` | point out common mistakes |
| `cargo doc --open` | build and open documentation |

In Daedalus Rust, the **Cargo** window runs these with one click.

## Adding a crate

`cargo add` writes the dependency into `Cargo.toml`:

```bash
cargo add rand
```

```toml
[dependencies]
rand = "0.9"
```

The next build downloads and compiles it. The exact versions chosen are saved in `Cargo.lock`, so everyone building the project gets the same ones.

## Versions

`"0.9"` means "0.9 or any later compatible release". Cargo follows *semantic versioning*: a change to the first non-zero number (`1.x` to `2.0`, or `0.9` to `0.10`) can break your code, so Cargo never upgrades past it on its own. `cargo update` moves to the newest compatible versions.

## Your own modules count too

A project is a crate even without dependencies. Code from the standard library is always available without adding anything:

```rust run
use std::collections::HashMap;

fn main() {
    let mut stock = HashMap::new();
    stock.insert("apples", 12);
    stock.insert("pears", 4);
    let mut items: Vec<_> = stock.iter().collect();
    items.sort();
    for (fruit, n) in items {
        println!("{fruit}: {n}");
    }
}
```

```output
apples: 12
pears: 4
```

## Workspaces

A large project can hold several crates in one *workspace* that share a `Cargo.lock` and a `target` folder:

```toml
[workspace]
members = ["app", "core", "ui"]
```

Daedalus itself is built this way.

```quiz
? Which command checks for errors fastest, without producing a program?
- cargo build
* cargo check
- cargo run

? Where are a project's dependencies listed?
* Cargo.toml
- Cargo.lock
- src/main.rs

? What is a shared Rust library called?
- a package.json
* a crate
- a gem
```
