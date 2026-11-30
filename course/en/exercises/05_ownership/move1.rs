// 🦀 move1 — Moves
//
// A `String` has ONE SINGLE owner. When you pass it to a function
// that takes `String`, you GIVE it the string: it is "moved"
// and the old variable can't be used anymore.
//
// Make this code compile WITHOUT changing `saluer` (greet): the simplest solution
// here is to clone the string for the first call.

fn saluer(nom: String) -> String {
    format!("Salut {nom} !")
}

fn deux_saluts() -> (String, String) {
    let nom = String::from("Ferris");
    let a = saluer(nom);
    let b = saluer(nom);
    (a, b)
}

fn main() {
    println!("{:?}", deux_saluts());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deux_fois() {
        let (a, b) = deux_saluts();
        assert_eq!(a, "Salut Ferris !");
        assert_eq!(b, "Salut Ferris !");
    }
}
