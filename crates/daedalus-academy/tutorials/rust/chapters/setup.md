# Installing Rust and Cargo

Rust is installed with **rustup**, a tool that manages Rust versions and their components.

## Installing

| System | How |
|---|---|
| Linux, macOS | Run `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` in a terminal |
| Windows | Download and run `rustup-init.exe` from rustup.rs (it may ask for the Visual Studio C++ build tools) |

Then check that everything works:

```bash
rustc --version
cargo --version
```

`rustup update` upgrades to the newest stable Rust at any time.

> In Daedalus Academy, **Try it** compiles examples with the `rustc` installed on your computer. If it is missing, the Run console offers to install Rust for you.

## Compiling a single file

`rustc` compiles one source file into a program:

```bash
rustc main.rs
./main
```

On Windows the program is called `main.exe`.

## Cargo projects

Real projects use **Cargo**, Rust's build tool and package manager:

```bash
cargo new hello
cd hello
cargo run
```

`cargo new` creates this layout:

```text
hello/
├── Cargo.toml
└── src/
    └── main.rs
```

`Cargo.toml` describes the project and its dependencies:

```toml
[package]
name = "hello"
version = "0.1.0"
edition = "2021"

[dependencies]
```

## Everyday Cargo commands

| Command | What it does |
|---|---|
| `cargo run` | Build and run the program |
| `cargo build` | Build without running (`--release` for an optimised build) |
| `cargo check` | Check that the code compiles, quickly, without producing a program |
| `cargo test` | Run the tests |
| `cargo fmt` | Format the code |
| `cargo clippy` | Lint the code for common mistakes |
| `cargo add rand` | Add a dependency from crates.io |

## Checking your setup

This program prints which target your compiler builds for; it shows that compiling and running work:

```rust run
fn main() {
    println!("Rust works on {}!", std::env::consts::OS);
}
```

```quiz
? Which tool installs and updates Rust?
* rustup
- rustc
- crates.io

? Which command creates a new project?
- cargo init-project
* cargo new
- rustc new

? What is `cargo check` for?
- Running the tests
* Checking that the code compiles, without building a program
- Checking for security issues
```
