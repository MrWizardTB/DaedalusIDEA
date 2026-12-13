# Operators

An operator combines values into a new value: `+` adds, `==` compares, `&&` joins conditions. Both sides of an arithmetic or comparison operator must have the **same type**; Rust never mixes `i32` and `f64` for you.

## Arithmetic

| Operator | Meaning | `17 ? 5` |
|---|---|---|
| `+` | add | 22 |
| `-` | subtract | 12 |
| `*` | multiply | 85 |
| `/` | divide | 3 |
| `%` | remainder | 2 |

Dividing two integers drops the fraction. Use floats when you want it:

```rust run
fn main() {
    let a = 17;
    let b = 5;
    println!("{} {} {} {} {}", a + b, a - b, a * b, a / b, a % b);
    println!("{}", 17.0 / 5.0);
    println!("{}", a as f64 / b as f64);
}
```

```output
22 12 85 3 2
3.4
3.4
```

## Compound assignment

`x += 1` is short for `x = x + 1`. The same works for `-=`, `*=`, `/=` and `%=`. Rust has no `++` or `--`.

```rust run
fn main() {
    let mut score = 10;
    score += 5;
    score *= 2;
    score -= 1;
    println!("{score}");
}
```

```output
29
```

## Comparison

`==`, `!=`, `<`, `>`, `<=` and `>=` give a `bool`:

```rust run
fn main() {
    let age = 20;
    println!("{}", age >= 18);
    println!("{}", age == 21);
    println!("{}", "apple" < "banana");
}
```

```output
true
false
true
```

## Logical

`&&` (and), `||` (or) and `!` (not) work on `bool`. They *short-circuit*: the right side runs only when it can change the answer.

```rust run
fn main() {
    let has_ticket = true;
    let is_vip = false;
    let age = 16;
    println!("{}", has_ticket && age >= 18);
    println!("{}", has_ticket || is_vip);
    println!("{}", !is_vip);
}
```

```output
false
true
true
```

## Bitwise

These work on the bits of integers: `&` (and), `|` (or), `^` (xor), `!` (not), `<<` and `>>` (shift).

```rust run
fn main() {
    let a: u8 = 0b1100;
    let b: u8 = 0b1010;
    println!("{:04b}", a & b);
    println!("{:04b}", a | b);
    println!("{:04b}", a ^ b);
    println!("{}", 1 << 4);
    println!("{}", 64 >> 2);
}
```

```output
1000
1110
0110
16
16
```

## Overflow

An integer that goes past its limit is a bug. In a debug build the program stops with a panic; methods such as `checked_add` and `wrapping_add` say what you want instead:

```rust run
fn main() {
    let x: u8 = 250;
    println!("{:?}", x.checked_add(10));
    println!("{:?}", x.checked_add(5));
    println!("{}", x.wrapping_add(10));
    println!("{}", x.saturating_add(10));
}
```

```output
None
Some(255)
4
255
```

```quiz
? What is `7 / 2` in Rust when both are integers?
- 3.5
* 3
- 4

? Which of these is NOT a Rust operator?
- +=
- %
* ++

? In `a && b`, when is `b` evaluated?
* Only when a is true
- Always
- Only when a is false
```
