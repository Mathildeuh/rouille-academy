// ⏱️ Défi : Recherche dichotomique
//
// Dans un tableau TRIÉ, trouve la position de `cible` en coupant
// l'intervalle de recherche en deux à chaque étape (O(log n)).
// N'utilise pas `binary_search` ni `position` : c'est le défi !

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
