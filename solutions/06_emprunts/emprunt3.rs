// 🦀 emprunt3 — La règle d'or du borrow checker (solution)
//
// `nombres[0]` est un i32 (Copy) : on peut copier la valeur au lieu de
// garder une référence. La lecture est alors terminée avant le push.

fn ajouter_et_lire_premier() -> (i32, usize) {
    let mut nombres = vec![10, 20, 30];
    let premier = nombres[0];
    nombres.push(40);
    (premier, nombres.len())
}

fn main() {
    println!("{:?}", ajouter_et_lire_premier());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premier_et_taille() {
        assert_eq!(ajouter_et_lire_premier(), (10, 4));
    }
}
