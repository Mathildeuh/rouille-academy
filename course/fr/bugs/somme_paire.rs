// Bug du jour : Que les pairs
//
// `somme_paire` additionne les nombres pairs de la liste.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn somme_paire(nombres: &[i32]) -> i32 {
    let total = 0;
    for n in nombres {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
}

fn main() {
    println!("{}", somme_paire(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(somme_paire(&[1, 2, 3, 4]), 6);
        assert_eq!(somme_paire(&[]), 0);
    }
}
