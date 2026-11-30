// Bug du jour : Première lettre (solution)

fn premiere_lettre(mot: &str) -> Option<char> {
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
