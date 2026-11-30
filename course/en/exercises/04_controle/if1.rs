// 🦀 if1 — if is an expression
//
// In Rust, `if` returns a value: `let x = if cond { 1 } else { 2 };`
// But then EVERY branch must return a value of the same type.
//
// `taille` (size) must return "petit" (small) if n < 10, "moyen" (medium) if n < 100,
// and "grand" (large) otherwise. Some branches are missing!

fn taille(n: u32) -> &'static str {
    if n < 10 {
        "petit"
    }
}

fn main() {
    println!("{}", taille(42));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tailles() {
        assert_eq!(taille(3), "petit");
        assert_eq!(taille(42), "moyen");
        assert_eq!(taille(100), "grand");
        assert_eq!(taille(9), "petit");
    }
}
