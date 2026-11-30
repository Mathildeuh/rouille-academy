// 🦀 fonctions1 — Paramètres
//
// En Rust, le type de chaque paramètre doit être écrit : `fn f(x: i32)`.
// Le compilateur ne devine pas les types des paramètres (c'est voulu :
// la signature d'une fonction est un contrat clair).

fn carre(n) -> i32 {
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
