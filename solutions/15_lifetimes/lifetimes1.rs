// 🦀 lifetimes1 — Annoter une lifetime (solution)

fn le_plus_long<'a>(x: &'a str, y: &'a str) -> &'a str {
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
