// 🦀 boucles2 — while
//
// La conjecture de Syracuse : partant de n, si n est pair on le divise par 2,
// sinon on le remplace par 3n + 1. On recommence jusqu'à atteindre 1.
//
// `etapes_syracuse` compte le nombre d'étapes pour arriver à 1.
// Exemple : 6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1 : 8 étapes.
//
// La boucle `while` ci-dessous est presque juste… mais le corps est vide !
// (Rassure-toi : si tu fais une boucle infinie, la vérification s'arrête
//  toute seule au bout de 30 secondes.)

fn etapes_syracuse(depart: u64) -> u32 {
    let mut n = depart;
    let mut etapes = 0;
    while n != 1 {
        // TODO : fais évoluer `n` et compte les étapes.
        break; // ← à retirer quand ta boucle est prête
    }
    etapes
}

fn main() {
    println!("{}", etapes_syracuse(27));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syracuse() {
        assert_eq!(etapes_syracuse(1), 0);
        assert_eq!(etapes_syracuse(6), 8);
        assert_eq!(etapes_syracuse(27), 111);
    }
}
