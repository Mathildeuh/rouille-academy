// 🦀 boucles1 — La boucle for
//
// `for i in 1..=n` parcourt les nombres de 1 à n INCLUS.
// (`1..n` s'arrête à n - 1.)
//
// Additionne tous les nombres de 1 à n avec une boucle `for`.

fn somme_jusqua(n: u32) -> u32 {
    let mut total = 0;
    // TODO : une boucle for qui ajoute chaque nombre à `total`
    total
}

fn main() {
    println!("{}", somme_jusqua(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sommes() {
        assert_eq!(somme_jusqua(1), 1);
        assert_eq!(somme_jusqua(4), 10);
        assert_eq!(somme_jusqua(100), 5050);
        assert_eq!(somme_jusqua(0), 0);
    }
}
