// Bug du jour : Sur un autre fil
//
// `longueur_ailleurs` calcule la longueur du nom sur un autre fil d'exécution.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

use std::thread;

fn longueur_ailleurs(nom: String) -> usize {
    let fil = thread::spawn(|| nom.len());
    fil.join().unwrap()
}

fn main() {
    println!("{}", longueur_ailleurs(String::from("ferris")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(longueur_ailleurs(String::from("ferris")), 6);
    }
}
