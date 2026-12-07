# File Input and Output

The module `std::fs` reads and writes files. Every file operation can fail (the file is missing, the disk is full, you lack permission), so each one returns a `Result`.

## Writing a file

`fs::write` creates the file, or replaces it if it exists:

```rust run
use std::fs;

fn main() {
    fs::write("notes.txt", "first line\nsecond line\n").expect("could not write");
    println!("saved");
}
```

```output
saved
```

## Reading a file

`fs::read_to_string` returns the whole file as one `String`:

```rust run
use std::fs;

fn main() {
    fs::write("notes.txt", "first line\nsecond line\n").unwrap();
    let text = fs::read_to_string("notes.txt").unwrap();
    for (i, line) in text.lines().enumerate() {
        println!("{}: {line}", i + 1);
    }
}
```

```output
1: first line
2: second line
```

## Handling errors

`unwrap` stops the program on failure. For a missing file you usually want a message instead:

```rust run
use std::fs;

fn main() {
    match fs::read_to_string("does-not-exist.txt") {
        Ok(text) => println!("{} bytes", text.len()),
        Err(e) => println!("could not open: {:?}", e.kind()),
    }
}
```

```output
could not open: NotFound
```

Inside a function that returns `Result`, the `?` operator passes the error up instead:

```rust run
use std::fs;
use std::io;

fn word_count(path: &str) -> io::Result<usize> {
    let text = fs::read_to_string(path)?;
    Ok(text.split_whitespace().count())
}

fn main() {
    fs::write("poem.txt", "the rain in spain\nfalls mainly\n").unwrap();
    println!("{:?}", word_count("poem.txt").map_err(|e| e.kind()));
    println!("{:?}", word_count("missing.txt").map_err(|e| e.kind()));
}
```

```output
Ok(6)
Err(NotFound)
```

## Adding to a file

`OpenOptions` chooses how to open a file. `append(true)` writes at the end instead of replacing:

```rust run
use std::fs::{self, OpenOptions};
use std::io::Write;

fn main() {
    fs::write("log.txt", "started\n").unwrap();
    let mut file = OpenOptions::new().append(true).open("log.txt").unwrap();
    writeln!(file, "step 1 done").unwrap();
    writeln!(file, "step 2 done").unwrap();
    drop(file);
    print!("{}", fs::read_to_string("log.txt").unwrap());
}
```

```output
started
step 1 done
step 2 done
```

## Large files, line by line

`BufReader` reads a file a piece at a time, so even a huge file never has to fit in memory:

```rust run
use std::fs::{self, File};
use std::io::{BufRead, BufReader};

fn main() {
    fs::write("scores.csv", "ana,12\nben,7\ncai,15\n").unwrap();
    let reader = BufReader::new(File::open("scores.csv").unwrap());
    let mut best = ("", 0);
    let mut names = Vec::new();
    for line in reader.lines() {
        names.push(line.unwrap());
    }
    for row in &names {
        let (name, score) = row.split_once(',').unwrap();
        let score: i32 = score.parse().unwrap();
        if score > best.1 {
            best = (name, score);
        }
    }
    println!("best: {} with {}", best.0, best.1);
}
```

```output
best: cai with 15
```

## Files and folders

```rust run
use std::fs;
use std::path::Path;

fn main() {
    fs::create_dir_all("data/2026").unwrap();
    fs::write("data/2026/a.txt", "a").unwrap();
    fs::copy("data/2026/a.txt", "data/2026/b.txt").unwrap();
    fs::rename("data/2026/b.txt", "data/2026/c.txt").unwrap();

    let mut names: Vec<String> = fs::read_dir("data/2026")
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    println!("{names:?}");
    println!("b exists? {}", Path::new("data/2026/b.txt").exists());

    fs::remove_dir_all("data").unwrap();
    println!("cleaned up");
}
```

```output
["a.txt", "c.txt"]
b exists? false
cleaned up
```

```quiz
? What does `fs::write` do when the file already exists?
* Replaces its contents
- Adds to the end
- Fails with an error

? Which type reads a file a piece at a time?
- String
* BufReader
- Path

? What does `?` do with an error inside a function returning Result?
- Ignores it
- Stops the program
* Returns it to the caller
```
