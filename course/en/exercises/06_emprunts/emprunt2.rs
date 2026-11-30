// 🦀 emprunt2 — Mutable borrow &mut
//
// A `&` reference only lets you READ. To MODIFY a borrowed
// value, you need a mutable reference `&mut`… and the original
// variable must itself be `mut`.
//
// Three small fixes are needed here.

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
