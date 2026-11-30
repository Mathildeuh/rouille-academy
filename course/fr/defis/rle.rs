// ⏱️ Défi : Compression RLE
//
// ## Énoncé
// Écris `compresser(s)`, qui remplace chaque suite de caractères identiques
// par sa longueur suivie du caractère (« Run-Length Encoding »).
// - Un caractère seul donne `1` suivi du caractère.
// - Le compte peut dépasser 9 : douze `a` donnent `12a`.
// - Ça marche avec n'importe quel caractère, même un emoji.
//
// ## Exemples
// ```
// compresser("aaabccdddd") → "3a1b2c4d"
// compresser("abc")        → "1a1b1c"
// compresser("🦀🦀")       → "2🦀"
// compresser("")           → ""
// ```
//
// ## Piste
// Parcours `s.chars()` en retenant le caractère en cours et son compte.
// Quand le caractère change, ajoute « compte + caractère » au résultat
// (`format!` ou `push_str`). N'oublie pas la dernière suite à la fin !

fn compresser(s: &str) -> String {
    todo!()
}

fn main() {
    println!("{}", compresser("aaabccdddd"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compresse() {
        assert_eq!(compresser("aaabccdddd"), "3a1b2c4d");
        assert_eq!(compresser("abc"), "1a1b1c");
        assert_eq!(compresser(""), "");
        assert_eq!(compresser("🦀🦀"), "2🦀");
        assert_eq!(compresser("aaaaaaaaaaaab"), "12a1b");
    }
}
