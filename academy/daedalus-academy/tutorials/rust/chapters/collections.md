# Vectors, Strings and HashMaps

The standard library's collections store data on the heap, so they can grow and shrink while the program runs.

## Vec<T>

A vector is a growable list of values of one type.

```rust run
fn main() {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(4);

    let w = vec![10, 20, 30];
    println!("{:?} {:?}", v, w);
    println!("len {} first {} last {:?}", v.len(), v[0], v.last());
    println!("{:?}", v.get(10));

    v.sort();
    println!("{:?}", v);
    v.retain(|&x| x != 3);
    println!("{:?} contains 4: {}", v, v.contains(&4));
}
```

```output
[3, 1, 4] [10, 20, 30]
len 3 first 3 last Some(4)
None
[1, 3, 4]
[1, 4] contains 4: true
```

`v[10]` would panic; `v.get(10)` returns an `Option` instead.

## Iterating over a vector

```rust run
fn main() {
    let mut prices = vec![10.0, 25.0, 7.5];

    for p in &prices {
        print!("{p} ");
    }
    println!();

    for p in &mut prices {
        *p *= 1.1;
    }
    println!("{:.2?}", prices);

    let total: f64 = prices.iter().sum();
    println!("{total:.2}");
}
```

```output
10 25 7.5 
[11.00, 27.50, 8.25]
46.75
```

Loop over `&v` to read, `&mut v` to change, and `v` itself to consume the vector.

## String

`String` is a growable UTF-8 text buffer. Ways to build one:

```rust run
fn main() {
    let mut s = String::new();
    s.push_str("Hello");
    s.push(',');
    s += " world";
    let t = format!("{s}! ({} bytes)", s.len());
    println!("{t}");

    let csv = ["a", "b", "c"].join(",");
    println!("{csv}");
    let lines: Vec<String> = "x\ny".lines().map(String::from).collect();
    println!("{:?}", lines);
}
```

```output
Hello, world! (12 bytes)
a,b,c
["x", "y"]
```

## HashMap<K, V>

A hash map stores key → value pairs. Import it from `std::collections`.

```rust run
use std::collections::HashMap;

fn main() {
    let mut scores: HashMap<&str, u32> = HashMap::new();
    scores.insert("blue", 10);
    scores.insert("red", 50);
    scores.insert("blue", 25);       // replaces the old value

    println!("{:?}", scores.get("blue"));
    println!("{:?}", scores.get("green"));
    println!("{}", scores.contains_key("red"));

    *scores.entry("green").or_insert(0) += 5;
    let mut keys: Vec<_> = scores.keys().collect();
    keys.sort();
    println!("{:?}", keys);
}
```

```output
Some(25)
None
true
["blue", "green", "red"]
```

The iteration order of a `HashMap` is not defined, which is why the keys are sorted before printing. Use `BTreeMap` when you want keys in order.

## Counting words

The `entry` API makes counting easy:

```rust run
use std::collections::BTreeMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts = BTreeMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    for (word, n) in &counts {
        println!("{word}: {n}");
    }
}
```

```output
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

## Other collections

| Type | Use it for |
|---|---|
| `VecDeque` | A queue: fast push and pop at both ends |
| `HashSet`, `BTreeSet` | Unique values |
| `BTreeMap` | A map with sorted keys |
| `BinaryHeap` | A priority queue |

```quiz
? What does `v.get(99)` return when `v` has 3 items?
- It panics
* None
- 0

? Which map keeps its keys sorted?
- HashMap
* BTreeMap

? How do you add 1 to a counter in a map, starting at 0 if the key is new?
* *map.entry(key).or_insert(0) += 1;
- map[key] += 1;
- map.add(key, 1);
```
