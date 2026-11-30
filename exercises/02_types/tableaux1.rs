// 🦀 tableaux1 — Les tableaux
//
// Un tableau a une taille FIXE connue à la compilation : [u32; 5].
// On le crée avec [1, 2, 3] ou [0; 5] (cinq zéros).
//
// `podium` reçoit les scores de 5 joueurs et renvoie les 3 meilleurs,
// du plus grand au plus petit.
// Indice : copie le tableau dans une variable `mut`, trie-la avec `.sort()`,
// puis prends les éléments de la fin : t[4], t[3], t[2].

fn podium(scores: [u32; 5]) -> [u32; 3] {
    // TODO
    [0; 3]
}

fn main() {
    println!("{:?}", podium([10, 50, 20, 40, 30]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_meilleurs() {
        assert_eq!(podium([10, 50, 20, 40, 30]), [50, 40, 30]);
        assert_eq!(podium([7, 7, 1, 7, 2]), [7, 7, 7]);
    }
}
