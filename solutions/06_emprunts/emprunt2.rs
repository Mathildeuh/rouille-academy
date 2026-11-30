// 🦀 emprunt2 — Emprunt mutable &mut (solution)

fn crier(s: &mut String) {
    s.push_str(" !!!");
}

fn message() -> String {
    let mut texte = String::from("Rust");
    crier(&mut texte);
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
