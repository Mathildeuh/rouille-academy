// 🦀 lifetimes1 — Annotating a lifetime (solution)

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    println!("{}", longest("crab", "lobster"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_longer() {
        assert_eq!(longest("crab", "lobster"), "lobster");
        assert_eq!(longest("rust", "go"), "rust");
        assert_eq!(longest("ab", "cd"), "ab");
    }
}
