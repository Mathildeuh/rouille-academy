// ⏱️ Défi : Chiffres romains
//
// ## Énoncé
// Écris `romain_vers_entier(s)`, qui convertit un nombre en chiffres romains
// en entier. Valeurs : I=1, V=5, X=10, L=50, C=100, D=500, M=1000.
// - En général, on additionne : `VI` = 5 + 1 = 6.
// - Un symbole placé juste avant un symbole plus grand se soustrait :
//   `IV` = 4, `XC` = 90, `CM` = 900.
// - Le texte est toujours un nombre romain valide, en majuscules.
//
// ## Exemples
// ```
// romain_vers_entier("III")     → 3
// romain_vers_entier("IX")      → 9
// romain_vers_entier("LVIII")   → 58
// romain_vers_entier("MCMXCIV") → 1994 (M + CM + XC + IV)
// ```
//
// ## Piste
// Transforme chaque lettre en valeur (`match`). Parcours les valeurs : si la
// suivante est plus grande, soustrais la valeur actuelle, sinon ajoute-la.

fn romain_vers_entier(s: &str) -> u32 {
    todo!()
}

fn main() {
    println!("{}", romain_vers_entier("MMXXIV"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        assert_eq!(romain_vers_entier("III"), 3);
        assert_eq!(romain_vers_entier("IV"), 4);
        assert_eq!(romain_vers_entier("IX"), 9);
        assert_eq!(romain_vers_entier("LVIII"), 58);
        assert_eq!(romain_vers_entier("MCMXCIV"), 1994);
        assert_eq!(romain_vers_entier("MMXXIV"), 2024);
    }
}
