// 🦀 fonctions1 — Paramètres (solution)

fn carre(n: i32) -> i32 {
    n * n
}

fn main() {
    println!("{}", carre(7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carres() {
        assert_eq!(carre(7), 49);
        assert_eq!(carre(-3), 9);
    }
}
