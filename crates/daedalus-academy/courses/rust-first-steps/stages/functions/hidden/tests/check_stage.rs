use academy_rust::*;

#[test]
fn greets() {
    assert_eq!(greet("Ada"), "Hello, Ada!");
    assert_eq!(greet(""), "Hello, !");
}

#[test]
fn picks_the_larger() {
    assert_eq!(max_of(3, 9), 9);
    assert_eq!(max_of(-1, -5), -1);
    assert_eq!(max_of(4, 4), 4);
}
