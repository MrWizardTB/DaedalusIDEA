/// A friendly greeting for `name`.
pub fn greet(name: &str) -> String {
    format!("Hello, {name}!")
}

/// The larger of two numbers.
pub fn max_of(a: i32, b: i32) -> i32 {
    if a > b { a } else { b }
}
