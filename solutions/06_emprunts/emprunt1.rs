// 🦀 emprunt1 — Emprunter avec & (solution)

fn longueur(s: &str) -> usize {
    s.chars().count()
}

fn mesurer() -> (usize, String) {
    let mot = String::from("rouille");
    let n = longueur(&mot);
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
