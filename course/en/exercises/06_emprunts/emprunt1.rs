// 🦀 emprunt1 — Borrowing with &
//
// Rather than giving a value away (move), you can LEND it with a
// `&` reference. The function can read it, then the owner gets it back.
//
// Change `longueur` (length) so it BORROWS the string instead of taking it.
// Don't use clone(): that would be cheating!

fn longueur(s: String) -> usize {
    s.chars().count()
}

fn mesurer() -> (usize, String) {
    let mot = String::from("rouille");
    let n = longueur(mot);
    (n, mot)
}

fn main() {
    println!("{:?}", mesurer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mesure_et_garde() {
        assert_eq!(mesurer(), (7, String::from("rouille")));
        assert_eq!(longueur(&String::from("été")), 3);
    }
}
