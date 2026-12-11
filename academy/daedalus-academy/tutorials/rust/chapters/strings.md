# Strings

Rust has two main string types:

- `String`: text you own. It lives on the heap and can grow and change.
- `&str` (a *string slice*): a view into text stored somewhere else, such as a literal in your program or part of a `String`.

## Creating strings

```rust run
fn main() {
    let literal: &str = "hello";
    let owned: String = String::from("hello");
    let also_owned = "hello".to_string();
    let empty = String::new();

    println!("{literal} {owned} {also_owned} [{empty}]");
    println!("same text? {}", literal == owned);
}
```

```output
hello hello hello []
same text? true
```

## Growing a String

A `String` must be `mut` to change. `push_str` adds text and `push` adds one character:

```rust run
fn main() {
    let mut s = String::from("Rust");
    s.push_str(" is");
    s.push(' ');
    s.push_str("fast");
    s.push('!');
    println!("{s}");
    println!("{} bytes", s.len());
}
```

```output
Rust is fast!
13 bytes
```

## Joining strings

`+` takes ownership of the left `String` and borrows the right side. For more than two pieces, `format!` is clearer and moves nothing:

```rust run
fn main() {
    let first = String::from("Ada");
    let last = String::from("Lovelace");

    let full = first + " " + &last;   // `first` is moved here
    println!("{full}");

    let city = "London";
    let line = format!("{full} was born in {city}.");
    println!("{line}");
}
```

```output
Ada Lovelace
Ada Lovelace was born in London.
```

## Useful methods

```rust run
fn main() {
    let s = "  The quick brown fox  ";
    let t = s.trim();
    println!("[{t}]");
    println!("{}", t.to_uppercase());
    println!("{}", t.replace("quick", "slow"));
    println!("starts with The? {}", t.starts_with("The"));
    println!("contains fox? {}", t.contains("fox"));
    println!("position of brown: {:?}", t.find("brown"));
    let words: Vec<&str> = t.split(' ').collect();
    println!("{words:?}");
}
```

```output
[The quick brown fox]
THE QUICK BROWN FOX
The slow brown fox
starts with The? true
contains fox? true
position of brown: Some(10)
["The", "quick", "brown", "fox"]
```

## Characters, not indexes

Strings are UTF-8, so one character can take several bytes. Rust does not let you write `s[0]`; walk the characters instead:

```rust run
fn main() {
    let word = "héllo";
    println!("{} bytes, {} characters", word.len(), word.chars().count());
    for c in word.chars() {
        print!("{c} ");
    }
    println!();
    let reversed: String = word.chars().rev().collect();
    println!("{reversed}");
}
```

```output
6 bytes, 5 characters
h é l l o 
olléh
```

## Converting

```rust run
fn main() {
    let n: i32 = "42".parse().unwrap();
    println!("{}", n + 1);

    let text = 3.5.to_string();
    println!("{text}");

    let bad: Result<i32, _> = "forty".parse::<i32>();
    println!("{}", bad.is_err());
}
```

```output
43
3.5
true
```

A function that only reads text should take `&str`: then it accepts both literals and `&String`.

```quiz
? Which type owns its text and can grow?
* String
- &str
- char

? What does `"héllo".len()` return?
- 5
* 6
- 10

? After `let full = first + &last;`, can you still use `first`?
- Yes
* No, it was moved into full
```
