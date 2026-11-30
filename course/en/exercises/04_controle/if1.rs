// 🦀 if1 — if is an expression
//
// In Rust, `if` returns a value: `let x = if cond { 1 } else { 2 };`
// But then EVERY branch must return a value of the same type.
//
// `size` must return "small" (small) if n < 10, "medium" (medium) if n < 100,
// and "big" (large) otherwise. Some branches are missing!

fn size(n: u32) -> &'static str {
    if n < 10 {
        "small"
    }
}

fn main() {
    println!("{}", size(42));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size(3), "small");
        assert_eq!(size(42), "medium");
        assert_eq!(size(100), "big");
        assert_eq!(size(9), "small");
    }
}
