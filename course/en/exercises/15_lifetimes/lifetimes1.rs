// 🦀 lifetimes1 — Annotating a lifetime
//
// When a function gets TWO references and returns one, Rust can't
// guess which one the result is tied to. You say so with a
// lifetime `'a`:
//     fn f<'a>(x: &'a str, y: &'a str) -> &'a str
// It means: "the result lives at most as long as x AND y".

fn le_plus_long(x: &str, y: &str) -> &str {
    if x.len() >= y.len() { x } else { y }
}

fn main() {
    println!("{}", le_plus_long("crabe", "homard"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plus_long() {
        assert_eq!(le_plus_long("crabe", "homard"), "homard");
        assert_eq!(le_plus_long("rust", "go"), "rust");
        assert_eq!(le_plus_long("ab", "cd"), "ab");
    }
}
