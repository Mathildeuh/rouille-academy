// Bug du jour : Trois fois la même carte
//
// `trois_fois` renvoie un paquet de trois copies de la carte.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

#[derive(Debug)]
struct Carte {
    nom: String,
}

fn trois_fois(c: Carte) -> Vec<Carte> {
    let mut paquet = Vec::new();
    for _ in 0..3 {
        paquet.push(c);
    }
    paquet
}

fn main() {
    println!("{:?}", trois_fois(Carte { nom: String::from("as") }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        let p = trois_fois(Carte { nom: String::from("as") });
        assert_eq!(p.len(), 3);
        assert_eq!(p[2].nom, "as");
    }
}
