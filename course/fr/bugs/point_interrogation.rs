// Bug du jour : Le point d'interrogation
//
// `addition` lit deux nombres écrits en texte et renvoie leur somme, ou l'erreur de lecture.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn addition(a: &str, b: &str) -> i32 {
    let x: i32 = a.parse()?;
    let y: i32 = b.parse()?;
    x + y
}

fn main() {
    println!("{:?}", addition("2", "3"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(addition("2", "3"), Ok(5));
        assert!(addition("x", "1").is_err());
    }
}
