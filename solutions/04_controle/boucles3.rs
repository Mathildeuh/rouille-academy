// 🦀 boucles3 — loop et break avec valeur (solution)

fn premiere_puissance_de_deux_apres(n: u32) -> u32 {
    let mut p = 1;
    loop {
        if p > n {
            break p;
        }
        p *= 2;
    }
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
