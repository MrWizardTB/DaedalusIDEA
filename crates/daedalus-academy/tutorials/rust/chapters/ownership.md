# Ownership

Ownership is the idea that makes Rust unique. It is how Rust manages memory **without a garbage collector and without manual freeing**. There are three rules:

1. Each value has a single **owner** (a variable).
2. There can only be **one owner at a time**.
3. When the owner goes **out of scope**, the value is dropped and its memory is freed.

## The stack and the heap

Simple values with a known size, like integers, live on the *stack* and are cheap to copy. Values that can grow, like a `String` or a `Vec`, keep their contents on the *heap*, and the variable holds a pointer to it. Ownership matters most for heap values.

## Moves

Assigning a `String` to another variable **moves** it: the first variable is no longer valid. This prevents two variables from freeing the same memory.

```rust run
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;            // s1 is moved into s2
    println!("{s2}");
    // println!("{s1}");    // error: borrow of moved value: `s1`
}
```

```output
hello
```

## Copy types

Integers, floats, `bool`, `char` and tuples of them implement `Copy`: assigning makes a copy and both variables stay valid.

```rust run
fn main() {
    let a = 5;
    let b = a;
    println!("{a} {b}");
}
```

```output
5 5
```

## Clone

To really duplicate heap data, call `.clone()`. It is explicit because it can be expensive:

```rust run
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();
    println!("{s1} and {s2}");
}
```

```output
hello and hello
```

## Ownership and functions

Passing a value to a function moves it, just like assignment. Returning a value moves it back out:

```rust run
fn take(s: String) {
    println!("took {s}");
} // s is dropped here

fn give() -> String {
    String::from("a gift")
}

fn main() {
    let s = String::from("book");
    take(s);
    // s cannot be used here any more

    let g = give();
    println!("got {g}");
}
```

```output
took book
got a gift
```

Moving values in and out of every function would be tedious. The next chapter shows the solution: **borrowing**.

## Drop

When an owner goes out of scope, Rust calls `drop` automatically. You can see it with a type that prints when dropped:

```rust run
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropping {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("end of inner block");
    }
    println!("end of main");
}
```

```output
end of inner block
dropping b
end of main
dropping a
```

```quiz
? After `let b = a;` where `a` is a `String`, can you still use `a`?
- Yes, `a` and `b` share the string
* No, the string was moved into `b`
- Only to read it

? Why can you still use `x` after `let y = x;` when `x` is an `i32`?
* `i32` is `Copy`, so the value is copied
- Integers are stored on the heap
- Rust ignores ownership for local variables

? When is a value's memory freed?
- When the garbage collector runs
* When its owner goes out of scope
- When you call free()
```
