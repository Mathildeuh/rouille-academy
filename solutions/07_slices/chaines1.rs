// 🦀 chaines1 — String ou &str ? (solution)

fn presenter(prenom: &str, age: u32) -> String {
    format!("Je m'appelle {prenom} et j'ai {age} ans")
}

fn main() {
    println!("{}", presenter("Ferris", 8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn presentation() {
        assert_eq!(presenter("Ferris", 8), "Je m'appelle Ferris et j'ai 8 ans");
    }
}
