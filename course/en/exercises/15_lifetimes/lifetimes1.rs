// 🦀 lifetimes1 — Annotating a lifetime
//
// When a function gets TWO references and returns one, Rust can't
// guess which one the result is tied to. You say so with a
// lifetime `'a`:
//     fn f<'a>(x: &'a str, y: &'a str) -> &'a str
// It means: "the result lives at most as long as x AND y".

fn longest(x: &str, y: &str) -> &str {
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
