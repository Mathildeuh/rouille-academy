// 🦀 emprunt2 — Emprunt mutable &mut
//
// Une référence `&` ne permet que de LIRE. Pour MODIFIER une valeur
// empruntée, il faut une référence mutable `&mut`… et la variable
// d'origine doit elle-même être `mut`.
//
// Trois petites corrections sont nécessaires ici.

fn crier(s: &String) {
    s.push_str(" !!!");
}

fn message() -> String {
    let texte = String::from("Rust");
    crier(&texte);
    texte
}

fn main() {
    println!("{}", message());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crie() {
        assert_eq!(message(), "Rust !!!");
    }
}
