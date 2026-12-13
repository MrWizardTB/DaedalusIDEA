# Slices and Strings

A *slice* is a reference to a contiguous part of a collection. It does not own anything; it borrows a view into data that something else owns.

## String slices

`&str` is a string slice. Take one with a range of **byte** positions:

```rust run
fn main() {
    let s = String::from("hello world");
    let hello = &s[0..5];
    let world = &s[6..];
    println!("{hello} | {world}");
}
```

```output
hello | world
```

String literals like `"hi"` are `&str` slices pointing into the program itself.

## String vs &str

| `String` | `&str` |
|---|---|
| Owns its text, on the heap | Borrows text owned by someone else |
| Can grow: `push_str`, `push` | Read-only view |
| Create with `String::from`, `to_string`, `format!` | String literals, or `&some_string[..]` |

Functions that only read text should take `&str`: then they accept both a `&String` and a literal.

```rust run
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

fn main() {
    let owned = String::from("borrow checker");
    println!("{}", first_word(&owned));
    println!("{}", first_word("ownership"));
}
```

```output
borrow
ownership
```

Because `first_word` returns a slice of its input, the compiler makes sure `owned` is not changed or dropped while the result is still used.

## UTF-8

Rust strings are UTF-8, so one character may take several bytes. Slicing in the middle of a character panics. Use `.chars()` to work with characters:

```rust run
fn main() {
    let word = "naïve";
    println!("{} bytes, {} chars", word.len(), word.chars().count());
    let reversed: String = word.chars().rev().collect();
    println!("{reversed}");
    for c in "añb".chars() {
        print!("[{c}]");
    }
    println!();
}
```

```output
6 bytes, 5 chars
evïan
[a][ñ][b]
```

## Array and vector slices

Slices work on arrays and vectors too; their type is `&[T]`:

```rust run
fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let a = [1, 2, 3, 4, 5];
    let v = vec![10, 20, 30];
    println!("{}", sum(&a[1..4]));
    println!("{}", sum(&v));
    println!("{:?}", &a[..2]);
}
```

```output
9
60
[1, 2]
```

## Common string methods

```rust run
fn main() {
    let s = "  Rust is fun  ";
    println!("[{}]", s.trim());
    println!("{}", s.trim().to_uppercase());
    println!("{}", s.contains("fun"));
    println!("{}", s.trim().replace("fun", "fast"));
    let words: Vec<&str> = s.split_whitespace().collect();
    println!("{:?}", words);
    let mut t = String::from("ab");
    t.push('c');
    t.push_str("def");
    println!("{t}");
}
```

```output
[Rust is fun]
RUST IS FUN
true
Rust is fast
["Rust", "is", "fun"]
abcdef
```

```quiz
? What is the type of the literal `"hello"`?
- String
* &str
- char

? Which parameter type accepts both `&String` and a string literal?
* &str
- String
- &String

? Why can't you write `s[0]` to get the first character of a String?
- Strings are immutable
* Strings are UTF-8 and characters may span several bytes
- Indexing only works on arrays of numbers
```
