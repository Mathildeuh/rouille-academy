// 🦀 traits2 — Default methods
//
// A trait can provide a DEFAULT implementation of a method,
// often built from the required methods.
//
// 1. In the `Animal` trait, give `intro` a default
//    implementation that returns "Je suis {nom} et je fais {cri}" (I'm {name} and I go {cry}).
// 2. `Cat` uses the default version.
// 3. `Parrot` overrides `intro`: it repeats its cry twice:
//    "Coco! Coco!"

trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
    fn intro(&self) -> String;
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
    // TODO: override presentation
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
