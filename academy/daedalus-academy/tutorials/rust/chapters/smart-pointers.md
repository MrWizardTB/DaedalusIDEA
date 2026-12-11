# Smart Pointers

A *smart pointer* is a value that acts like a reference but also owns data and adds abilities. `String` and `Vec` are smart pointers; this chapter covers `Box`, `Rc` and `RefCell`.

## Box<T>: a value on the heap

`Box::new(x)` puts `x` on the heap and gives you an owning pointer to it. Boxes are needed for *recursive* types, whose size could otherwise not be known:

```rust run
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

fn sum(list: &List) -> i32 {
    match list {
        Cons(value, rest) => value + sum(rest),
        Nil => 0,
    }
}

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{}", sum(&list));
}
```

```output
6
```

`Box<dyn Trait>`, which you met in the *Traits* chapter, stores values of different types behind one pointer type.

## Rc<T>: shared ownership

Sometimes one value has several owners, like a node shared by two lists. `Rc` (reference counted) keeps a count of owners and frees the value when the last one is gone:

```rust run
use std::rc::Rc;

fn main() {
    let shared = Rc::new(String::from("shared data"));
    println!("owners: {}", Rc::strong_count(&shared));
    let a = Rc::clone(&shared);
    {
        let b = Rc::clone(&shared);
        println!("owners: {} ({b})", Rc::strong_count(&shared));
    }
    println!("owners: {} ({a})", Rc::strong_count(&shared));
}
```

```output
owners: 1
owners: 3 (shared data)
owners: 2 (shared data)
```

`Rc::clone` only increases the count; it does not copy the data. `Rc` is for a single thread; across threads use `Arc`.

## RefCell<T>: mutation behind a shared reference

`Rc` gives shared, read-only access. `RefCell` moves the borrowing rules from compile time to run time, so you can change data even through a shared reference. Breaking the rules then panics instead of failing to compile:

```rust run
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Account {
    balance: i64,
}

fn main() {
    let account = Rc::new(RefCell::new(Account { balance: 100 }));
    let owner_a = Rc::clone(&account);
    let owner_b = Rc::clone(&account);

    owner_a.borrow_mut().balance -= 30;
    owner_b.borrow_mut().balance += 5;

    println!("{:?}", account.borrow());
}
```

```output
Account { balance: 75 }
```

## Choosing

| Type | Owners | Mutable? | Checked |
|---|---|---|---|
| `Box<T>` | One | If the box is `mut` | Compile time |
| `Rc<T>` | Many (one thread) | No | Compile time |
| `RefCell<T>` | One | Yes, through `&` | Run time |
| `Rc<RefCell<T>>` | Many | Yes | Run time |
| `Arc<Mutex<T>>` | Many (threads) | Yes | Run time, with locking |

> Reach for these only when plain ownership and borrowing do not fit. Most Rust code needs none of them.

```quiz
? Why does a recursive enum like a linked list need `Box`?
* Without it the type would have an infinite size
- Box makes it faster
- Enums cannot hold integers

? What does `Rc::clone(&x)` do?
- Deep-copies the data
* Adds an owner by increasing the reference count
- Moves x into a new Rc

? What happens if you break borrowing rules with RefCell?
- A compile error
* A panic at run time
- Nothing, RefCell has no rules
```
