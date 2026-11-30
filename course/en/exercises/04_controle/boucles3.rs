// 🦀 boucles3 — loop and break with a value
//
// `loop` loops forever… unless you leave it with `break`.
// Special feature: `break value;` turns the loop into an expression!
//     let x = loop { ...; break 42; };
//
// `premiere_puissance_de_deux_apres(n)` returns the smallest power
// of 2 strictly greater than n. Use `loop` and `break p`.

fn premiere_puissance_de_deux_apres(n: u32) -> u32 {
    let mut p = 1;
    let resultat = loop {
        // TODO: if p > n, leave the loop with the value p.
        //       otherwise, double p.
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
