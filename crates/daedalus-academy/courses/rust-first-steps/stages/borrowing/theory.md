# Borrowing and slices

Passing a value to a function **moves** it unless you pass a
**reference**: `&text` lends the data without giving it away. A `&str`
and a `&[T]` (a *slice*) are references to part of a string or a list.

```rust
fn first<'a>(items: &[&'a str]) -> Option<&'a str> {
    items.first().copied()
}
```

The `'a` is a **lifetime**: it says the word returned lives as long as
the words in the slice — Rust checks that you never return a reference
to something that is gone.

## Iterators

Most loops over data become iterator chains:

- `text.split_whitespace()` — the words of a string
- `.count()`, `.filter(...)`, `.map(...)`, `.max_by_key(...)`

`Option<T>` is either `Some(value)` or `None`; it replaces `null`.

**Your task:** finish `src/text.rs`. The functions from the previous
stage are already solved for you in `src/basics.rs`.
