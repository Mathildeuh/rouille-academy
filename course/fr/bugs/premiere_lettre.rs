// Bug du jour : Première lettre
//
// `premiere_lettre` renvoie la première lettre du mot, s'il y en a une.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn premiere_lettre(mot: &str) -> char {
    mot.chars().next()
}

fn main() {
    println!("{:?}", premiere_lettre("crabe"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(premiere_lettre("crabe"), Some('c'));
        assert_eq!(premiere_lettre(""), None);
    }
}
