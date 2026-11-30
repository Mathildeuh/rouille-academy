// Bug du jour : Pousse-toi
//
// `ajoute_fin` ajoute le mot « fin » et renvoie la longueur du premier mot.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn ajoute_fin(mots: &mut Vec<String>) -> usize {
    let premier = &mots[0];
    mots.push(String::from("fin"));
    premier.len()
}

fn main() {
    let mut mots = vec![String::from("crabe")];
    println!("{}", ajoute_fin(&mut mots));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        let mut v = vec![String::from("crabe")];
        assert_eq!(ajoute_fin(&mut v), 5);
        assert_eq!(v, ["crabe", "fin"]);
    }
}
