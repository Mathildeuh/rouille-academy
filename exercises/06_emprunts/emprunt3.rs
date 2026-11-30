// 🦀 emprunt3 — La règle d'or du borrow checker
//
// À un instant donné, tu peux avoir :
//   - SOIT autant de références `&` (lecture) que tu veux,
//   - SOIT UNE SEULE référence `&mut` (écriture).
// Jamais les deux en même temps.
//
// Ici, `premier` lit le vecteur pendant qu'on essaie de le modifier.
// Réorganise le code (sans clone) pour que la lecture soit terminée
// avant la modification : la valeur renvoyée doit rester la même.

fn ajouter_et_lire_premier() -> (i32, usize) {
    let mut nombres = vec![10, 20, 30];
    let premier = &nombres[0];
    nombres.push(40);
    (*premier, nombres.len())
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
