// ⏱️ Défi : Chiffres romains
//
// Convertis un nombre écrit en chiffres romains en entier.
// I=1 V=5 X=10 L=50 C=100 D=500 M=1000
// Règle : un symbole placé AVANT un symbole plus grand se soustrait
// (IV = 4, XC = 90, CM = 900).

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
