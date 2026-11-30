// 🦀 if1 — if est une expression
//
// En Rust, `if` renvoie une valeur : `let x = if cond { 1 } else { 2 };`
// Mais alors, TOUTES les branches doivent renvoyer une valeur du même type.
//
// `taille` doit renvoyer "petit" si n < 10, "moyen" si n < 100,
// et "grand" sinon. Il manque des branches !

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
