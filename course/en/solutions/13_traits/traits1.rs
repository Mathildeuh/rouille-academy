// 🦀 traits1 — Implementing a trait (solution)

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

impl Describe for Crab {
    fn describe(&self) -> String {
        format!("{} has {} legs", self.name, self.legs)
    }
}

impl Describe for Robot {
    fn describe(&self) -> String {
        format!("Robot model {}", self.model)
    }
}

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
