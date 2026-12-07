# Fearless Concurrency

Rust lets programs do several things at once with threads, and its ownership rules prevent *data races*, where two threads touch the same data unsafely, at compile time.

## Spawning threads

```rust run
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        let mut sum = 0u64;
        for i in 1..=1_000 {
            sum += i;
        }
        sum
    });

    println!("main keeps working...");
    let result = handle.join().unwrap();
    println!("thread result: {result}");
}
```

```output
main keeps working...
thread result: 500500
```

`join` waits for the thread to finish and returns what its closure returned.

## move closures

A thread may outlive the function that started it, so its closure must own what it uses. `move` transfers ownership into the thread:

```rust run
use std::thread;

fn main() {
    let names = vec!["a", "b", "c"];
    let handle = thread::spawn(move || names.len());
    println!("{}", handle.join().unwrap());
}
```

```output
3
```

## Channels: passing messages

A channel sends values from one thread to another. "Do not communicate by sharing memory; share memory by communicating."

```rust run
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    for id in 0..3 {
        let tx = tx.clone();
        thread::spawn(move || {
            tx.send(id * 10).unwrap();
        });
    }
    drop(tx);   // close our copy so the loop below can end

    let mut received: Vec<i32> = rx.iter().collect();
    received.sort();
    println!("{:?}", received);
}
```

```output
[0, 10, 20]
```

Threads finish in any order, which is why the results are sorted before printing.

## Shared state: Arc and Mutex

To share data that threads change, wrap it in a `Mutex` (one thread at a time) inside an `Arc` (shared ownership across threads):

```rust run
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                *counter.lock().unwrap() += 1;
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("{}", *counter.lock().unwrap());
}
```

```output
8000
```

Try replacing `Arc` with `Rc`: the program no longer compiles, because `Rc` is not safe to share between threads. That is the "fearless" part: the compiler catches the mistake.

## Scoped threads

`thread::scope` starts threads that may borrow local data, because they are guaranteed to finish before the scope ends:

```rust run
use std::thread;

fn main() {
    let data = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = data.split_at(3);
    let (a, b) = thread::scope(|s| {
        let a = s.spawn(|| left.iter().sum::<i32>());
        let b = s.spawn(|| right.iter().sum::<i32>());
        (a.join().unwrap(), b.join().unwrap())
    });
    println!("{a} + {b} = {}", a + b);
}
```

```output
6 + 15 = 21
```

```quiz
? What does `handle.join()` do?
* Waits for the thread to finish and returns its result
- Joins two threads into one
- Starts the thread

? Which type shares ownership across threads?
- Rc
* Arc
- Box

? What does a Mutex guarantee?
* Only one thread at a time can access the data
- The data never changes
- Threads run in order
```
