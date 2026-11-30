// 🦀 macros2 — Répétitions dans une macro
//
// Une macro peut accepter un nombre variable d'arguments grâce aux
// répétitions : `$( $x:expr ),*` capture une liste séparée par des virgules,
// et `$( ... )*` répète le code généré pour chaque élément.
//
// Fais en sorte que `somme!()` accepte n'importe quel nombre d'arguments :
//     somme!()          → 0
//     somme!(5)         → 5
//     somme!(1, 2, 3)   → 6
// Indice : `0 $( + $x )*`

macro_rules! somme {
    ($x:expr) => {
        $x
    };
}

fn main() {
    println!("{}", somme!(1, 2, 3));
}

#[cfg(test)]
mod tests {
    #[test]
    fn sommes() {
        assert_eq!(somme!(), 0);
        assert_eq!(somme!(5), 5);
        assert_eq!(somme!(1, 2, 3), 6);
        assert_eq!(somme!(10, -10, 7,), 7);
    }
}
