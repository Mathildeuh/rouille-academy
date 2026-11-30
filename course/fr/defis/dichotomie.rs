// ⏱️ Défi : Recherche dichotomique
//
// ## Énoncé
// Écris `chercher(v, cible)`, qui renvoie la position de `cible` dans le
// tableau `v`, déjà trié du plus petit au plus grand :
// - `Some(position)` si la cible y est ;
// - `None` sinon (y compris pour un tableau vide).
// Interdit : `binary_search`, `position`, `contains` ou un parcours case par
// case. Il faut couper la zone de recherche en deux à chaque étape.
//
// ## Exemples
// ```
// chercher(&[1, 3, 5, 7, 9], 7) → Some(3)
// chercher(&[1, 3, 5], 4)       → None
// chercher(&[], 1)              → None
// ```
//
// ## Piste
// Garde deux bornes `debut` et `fin` (la zone `debut..fin`). Regarde l'élément
// du milieu : trop petit, cherche à droite ; trop grand, cherche à gauche.
// Avec `fin` exclue, tu évites les soustractions qui passent sous zéro (`usize`).

fn chercher(v: &[i32], cible: i32) -> Option<usize> {
    todo!()
}

fn main() {
    println!("{:?}", chercher(&[1, 3, 5, 7, 9], 7));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve() {
        let v = [1, 3, 5, 7, 9, 11];
        for (i, x) in v.iter().enumerate() {
            assert_eq!(chercher(&v, *x), Some(i));
        }
    }

    #[test]
    fn ne_trouve_pas() {
        assert_eq!(chercher(&[1, 3, 5], 4), None);
        assert_eq!(chercher(&[1, 3, 5], 0), None);
        assert_eq!(chercher(&[1, 3, 5], 9), None);
        assert_eq!(chercher(&[], 1), None);
    }
}
