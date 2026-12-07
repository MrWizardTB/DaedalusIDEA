# Structs, enums and methods

A **struct** groups named fields; an **enum** is a value that is one of
several variants. Together they model your data:

```rust
enum Light { Red, Green }
struct Crossing { name: String, light: Light }
```

Methods live in an `impl` block. `&self` reads the value, `&mut self`
changes it:

```rust
impl Crossing {
    fn go(&mut self) { self.light = Light::Green; }
}
```

## `match`

`match` compares a value against patterns and must cover every case,
so you can't forget `None`:

```rust
match list.get(3) {
    Some(item) => println!("{item}"),
    None => println!("nothing there"),
}
```

**Your task:** complete the `TodoList` methods in `src/todo.rs` — a
small project you could keep growing on your own.
