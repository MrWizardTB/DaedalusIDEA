# Modules and Crates

As a program grows, you organise it into *modules*. A *crate* is a whole library or program, and *packages* of crates are shared on crates.io.

## Modules

`mod` creates a module. Items inside are **private** by default; `pub` makes them visible outside:

```rust run
mod geometry {
    pub const PI: f64 = 3.14159;

    pub fn circle_area(r: f64) -> f64 {
        PI * square(r)
    }

    fn square(x: f64) -> f64 {   // private helper
        x * x
    }

    pub mod shapes {
        #[derive(Debug)]
        pub struct Rect {
            pub w: f64,
            pub h: f64,
        }
    }
}

fn main() {
    println!("{:.2}", geometry::circle_area(2.0));
    let r = geometry::shapes::Rect { w: 1.0, h: 2.0 };
    println!("{:?} has area {}", r, r.w * r.h);
}
```

```output
12.57
Rect { w: 1.0, h: 2.0 } has area 2
```

Calling `geometry::square` from `main` would be an error: it is private.

## use

`use` brings a path into scope so you can write a shorter name:

```rust run
mod kitchen {
    pub mod tools {
        pub fn knife() -> &'static str { "knife" }
        pub fn pan() -> &'static str { "pan" }
    }
}

use kitchen::tools::{self, knife};
use std::collections::HashMap as Map;

fn main() {
    println!("{} {}", knife(), tools::pan());
    let mut m = Map::new();
    m.insert(1, "one");
    println!("{:?}", m.get(&1));
}
```

```output
knife pan
Some("one")
```

## Modules in files

In a Cargo project, modules usually live in their own files. `mod geometry;` in `main.rs` loads `src/geometry.rs` (or `src/geometry/mod.rs`):

```text
src/
├── main.rs        mod geometry;  use geometry::circle_area;
└── geometry.rs    pub fn circle_area(r: f64) -> f64 { ... }
```

Inside a module, `crate::` starts a path at the crate root, `super::` at the parent module, and `self::` at the current one.

## Crates and dependencies

A crate is either a **binary** (with `main`) or a **library**. Libraries from crates.io are added as dependencies in `Cargo.toml`:

```toml
[dependencies]
rand = "0.8"
serde = { version = "1", features = ["derive"] }
```

Or from the command line:

```bash
cargo add rand
```

Then use them by name: `use rand::Rng;`. Cargo downloads, compiles and caches them for you.

## Visibility at a glance

| Written | Visible to |
|---|---|
| (nothing) | The current module and its children |
| `pub` | Everyone who can see the module |
| `pub(crate)` | The whole crate, but not other crates |
| `pub(super)` | The parent module |

```quiz
? Are items in a module public or private by default?
- Public
* Private

? What does `use std::collections::HashMap;` do?
* Lets you write `HashMap` instead of the full path
- Copies HashMap into your crate
- Downloads HashMap from crates.io

? Where do you list a project's dependencies?
- main.rs
* Cargo.toml
- lib.rs
```
