// Bug du jour : Feu tricolore (solution)

#[derive(Debug, PartialEq)]
enum Feu {
    Rouge,
    Orange,
    Vert,
}

fn suivant(f: Feu) -> Feu {
    match f {
        Feu::Rouge => Feu::Vert,
        Feu::Vert => Feu::Orange,
        Feu::Orange => Feu::Rouge,
    }
}

fn main() {
    println!("{:?}", suivant(Feu::Rouge));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(suivant(Feu::Rouge), Feu::Vert);
        assert_eq!(suivant(Feu::Vert), Feu::Orange);
        assert_eq!(suivant(Feu::Orange), Feu::Rouge);
    }
}
