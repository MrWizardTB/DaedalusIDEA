use academy_rust::*;

#[test]
fn counts_words() {
    assert_eq!(word_count("one two  three\nfour"), 4);
    assert_eq!(word_count("   "), 0);
}

#[test]
fn finds_the_longest() {
    assert_eq!(longest(&["a", "abc", "ab", "xyz"]), Some("abc"));
    assert_eq!(longest(&[]), None);
}
