// 🦀 lifetimes1 — Annoter une lifetime
//
// Quand une fonction reçoit DEUX références et en renvoie une, Rust ne peut
// pas deviner à laquelle le résultat est lié. On l'indique avec une
// lifetime `'a` :
//     fn f<'a>(x: &'a str, y: &'a str) -> &'a str
// Cela signifie : « le résultat vit au plus aussi longtemps que x ET y ».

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
