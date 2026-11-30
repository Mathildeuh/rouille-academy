// 🦀 boucles3 — loop et break avec valeur
//
// `loop` boucle à l'infini… sauf si on en sort avec `break`.
// Particularité : `break valeur;` fait de la boucle une expression !
//     let x = loop { ...; break 42; };
//
// `premiere_puissance_de_deux_apres(n)` renvoie la plus petite puissance
// de 2 strictement supérieure à n. Utilise `loop` et `break p`.

fn premiere_puissance_de_deux_apres(n: u32) -> u32 {
    let mut p = 1;
    let resultat = loop {
        // TODO : si p > n, sors de la boucle avec la valeur p.
        //        sinon, double p.
        break 0;
    };
    resultat
}

fn main() {
    println!("{}", premiere_puissance_de_deux_apres(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puissances() {
        assert_eq!(premiere_puissance_de_deux_apres(0), 1);
        assert_eq!(premiere_puissance_de_deux_apres(1), 2);
        assert_eq!(premiere_puissance_de_deux_apres(100), 128);
        assert_eq!(premiere_puissance_de_deux_apres(128), 256);
    }
}
