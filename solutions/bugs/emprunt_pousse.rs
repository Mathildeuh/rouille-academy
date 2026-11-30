// Bug du jour : Pousse-toi (solution)

fn ajoute_fin(mots: &mut Vec<String>) -> usize {
    let n = mots[0].len();
    mots.push(String::from("fin"));
    n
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
