// Bug du jour : Sur un autre fil (solution)

use std::thread;

fn longueur_ailleurs(nom: String) -> usize {
    let fil = thread::spawn(move || nom.len());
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
