// 🦀 traits2 — Default methods (solution)

trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
    fn intro(&self) -> String {
        format!("I am {} and I say {}", self.name(), self.sound())
    }
}

struct Cat;
struct Parrot;

impl Animal for Cat {
    fn name(&self) -> String {
        "Minou".into()
    }
    fn sound(&self) -> String {
        "meow".into()
    }
}

impl Animal for Parrot {
    fn name(&self) -> String {
        "Coco".into()
    }
    fn sound(&self) -> String {
        "Coco!".into()
    }
    fn intro(&self) -> String {
        format!("{} {}", self.sound(), self.sound())
    }
}

fn main() {
    println!("{}", Cat.intro());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cat() {
        assert_eq!(Cat.intro(), "I am Minou and I say meow");
    }

    #[test]
    fn parrot() {
        assert_eq!(Parrot.intro(), "Coco! Coco!");
    }
}
