# Constants

A constant is a name for a value that never changes and is known before the program runs. Rust has two kinds: `const` and `static`.

## const

Write `const`, a name in `SCREAMING_SNAKE_CASE`, a type, and a value. The type is required: Rust never guesses it for a constant.

```rust run
const MAX_PLAYERS: u32 = 4;
const GREETING: &str = "Welcome";

fn main() {
    println!("{GREETING}! Up to {MAX_PLAYERS} players.");
}
```

```output
Welcome! Up to 4 players.
```

A constant can be declared anywhere, including outside every function, and it is visible in its whole scope. The compiler copies its value into each place that uses it.

## Computed at compile time

The value can be an expression, as long as the compiler can work it out without running your program:

```rust run
const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_DAY: u64 = SECONDS_PER_MINUTE * 60 * 24;

fn main() {
    println!("A day has {SECONDS_PER_DAY} seconds.");
    println!("A week has {} seconds.", SECONDS_PER_DAY * 7);
}
```

```output
A day has 86400 seconds.
A week has 604800 seconds.
```

Functions marked `const fn` can be called there too:

```rust run
const fn square(n: u32) -> u32 {
    n * n
}

const BOARD_CELLS: u32 = square(8);

fn main() {
    println!("A chess board has {BOARD_CELLS} cells.");
}
```

```output
A chess board has 64 cells.
```

## const versus let

| | `let` | `const` |
|---|---|---|
| Type | can be inferred | must be written |
| Can be `mut` | yes | never |
| Value known | when the program runs | when it compiles |
| Where | inside a function | anywhere |

## static

A `static` is like a constant, but it lives at one fixed address for the whole run of the program instead of being copied. Use it for large tables or when you need a reference that lasts forever:

```rust run
static PLANETS: [&str; 4] = ["Mercury", "Venus", "Earth", "Mars"];

fn main() {
    for (i, p) in PLANETS.iter().enumerate() {
        println!("{}: {p}", i + 1);
    }
}
```

```output
1: Mercury
2: Venus
3: Earth
4: Mars
```

When in doubt, choose `const`.

```quiz
? Which declaration compiles?
- const LIMIT = 10;
* const LIMIT: i32 = 10;
- const mut LIMIT: i32 = 10;

? When is the value of a const worked out?
* When the program compiles
- When main starts
- The first time it is used

? What is the usual naming style for constants?
- camelCase
- snake_case
* SCREAMING_SNAKE_CASE
```
