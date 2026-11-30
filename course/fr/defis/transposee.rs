// ⏱️ Défi : Matrice transposée
//
// ## Énoncé
// Écris `transposer(m)`, qui renvoie la transposée de la matrice `m` :
// la ligne 1 devient la colonne 1, la ligne 2 la colonne 2, etc.
// - Toutes les lignes ont la même longueur.
// - Une matrice vide donne une matrice vide.
//
// ## Exemples
// ```
// [[1, 2, 3],        [[1, 4],
//  [4, 5, 6]]   →     [2, 5],
//                     [3, 6]]
//
// [[7]]  →  [[7]]
// []     →  []
// ```
//
// ## Piste
// L'élément en ligne `i`, colonne `j` va en ligne `j`, colonne `i`.
// Le résultat a `m[0].len()` lignes ; la ligne `j` se construit avec
// `m.iter().map(|ligne| ligne[j]).collect()`.

fn transposer(m: &[Vec<i32>]) -> Vec<Vec<i32>> {
    todo!()
}

fn main() {
    println!("{:?}", transposer(&[vec![1, 2, 3], vec![4, 5, 6]]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transpose() {
        assert_eq!(transposer(&[vec![1, 2, 3], vec![4, 5, 6]]), vec![vec![1, 4], vec![2, 5], vec![3, 6]]);
        assert_eq!(transposer(&[vec![7]]), vec![vec![7]]);
        assert_eq!(transposer(&[]), Vec::<Vec<i32>>::new());
    }
}
