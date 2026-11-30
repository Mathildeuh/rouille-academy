// 🦀 traits1 — Implementing a trait
//
// A trait describes a BEHAVIOUR: a list of methods a type
// promises to provide. You implement it with `impl Trait for Type { ... }`.
//
// Implement `Describe` for `Crab` and for `Robot`:
//   - Crab { name: "Ferris", legs: 10 } → "Ferris has 10 legs"
//   - Robot { model: "R2" }              → "Robot model R2"

trait Describe {
    fn describe(&self) -> String;
}

struct Crab {
    name: String,
    legs: u32,
}

struct Robot {
    model: String,
}

// TODO: impl Describe for Crab
// TODO: impl Describe for Robot

fn introduce(thing: &impl Describe) -> String {
    format!("Here is: {}", thing.describe())
}

fn main() {
    let f = Crab { name: "Ferris".into(), legs: 10 };
    println!("{}", introduce(&f));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crab() {
        let f = Crab { name: "Ferris".into(), legs: 10 };
        assert_eq!(introduce(&f), "Here is: Ferris has 10 legs");
    }

    #[test]
    fn robot() {
        assert_eq!(Robot { model: "R2".into() }.describe(), "Robot model R2");
    }
}
