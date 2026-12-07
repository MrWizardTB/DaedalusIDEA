# References and Borrowing

A *reference* lets you use a value without taking ownership of it. Creating a reference is called **borrowing**. References are written with `&`.

```rust run
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let text = String::from("borrowed");
    let n = length(&text);
    println!("'{text}' has {n} bytes");
}
```

```output
'borrowed' has 8 bytes
```

`length` borrows the string; `text` still owns it and remains usable afterwards.

## Mutable references

A plain `&T` reference is read-only. To change a borrowed value, use a mutable reference `&mut T`, and the variable itself must be `mut`:

```rust run
fn shout(s: &mut String) {
    s.push_str("!!!");
}

fn main() {
    let mut s = String::from("hello");
    shout(&mut s);
    println!("{s}");
}
```

```output
hello!!!
```

## The borrowing rules

At any given time you can have **either**:

- any number of **shared** references (`&T`), **or**
- exactly **one mutable** reference (`&mut T`).

And references must always be **valid**: they can never outlive the value they point to.

These rules are checked at compile time by the *borrow checker*. They make data races impossible: nobody can change a value while someone else is reading it.

```rust run
fn main() {
    let mut list = vec![1, 2, 3];

    let first = &list[0];
    let second = &list[1];
    println!("{first} {second}");   // shared borrows end here

    let m = &mut list;               // now a mutable borrow is fine
    m.push(4);
    println!("{:?}", list);
}
```

```output
1 2
[1, 2, 3, 4]
```

A borrow lasts until its **last use**, not until the end of the block. That is why the mutable borrow above is allowed.

## What the compiler stops

This program would not compile, because it changes `list` while `first` still borrows it:

```rust
let mut list = vec![1, 2, 3];
let first = &list[0];
list.push(4);            // error: cannot borrow `list` as mutable
println!("{first}");     // because it is also borrowed as immutable
```

This is not pedantry: `push` may move the vector's elements to a bigger buffer, which would leave `first` pointing at freed memory.

## Dangling references are impossible

A function cannot return a reference to a value it created, because that value is dropped when the function ends. Return the owned value instead:

```rust run
fn make() -> String {
    let s = String::from("owned and returned");
    s
}

fn main() {
    println!("{}", make());
}
```

```output
owned and returned
```

## Dereferencing

`*` follows a reference to its value. For method calls and printing Rust does it automatically:

```rust run
fn add_one(n: &mut i32) {
    *n += 1;
}

fn main() {
    let mut x = 41;
    add_one(&mut x);
    println!("{x}");
}
```

```output
42
```

```quiz
? How many mutable references to the same value may exist at once?
- Any number
* One
- Two

? Can you have a shared reference and a mutable reference to the same value at the same time?
- Yes
* No
> While a value is shared, nobody may change it.

? What does `&mut` mean in `fn f(v: &mut Vec<i32>)`?
* `f` borrows the vector and may change it
- `f` takes ownership of the vector
- `f` gets a copy of the vector
```
