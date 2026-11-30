// 🦀 if1 — if est une expression (solution)

fn taille(n: u32) -> &'static str {
    if n < 10 {
        "petit"
    } else if n < 100 {
        "moyen"
    } else {
        "grand"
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
