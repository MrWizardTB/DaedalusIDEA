/// How many words `text` has (separated by whitespace).
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// The longest word in `words` (the first one on a tie), or None.
pub fn longest<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut best: Option<&'a str> = None;
    for w in words {
        if best.map_or(true, |b| w.len() > b.len()) {
            best = Some(w);
        }
    }
    best
}
