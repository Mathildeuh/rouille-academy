// 🦀 traits2 — Default methods
//
// A trait can provide a DEFAULT implementation of a method,
// often built from the required methods.
//
// 1. In the `Animal` trait, give `presentation` a default
//    implementation that returns "Je suis {nom} et je fais {cri}" (I'm {name} and I go {cry}).
// 2. `Chat` (cat) uses the default version.
// 3. `Perroquet` (parrot) overrides `presentation`: it repeats its cry twice:
//    "Coco ! Coco !"

trait Animal {
    fn nom(&self) -> String;
    fn cri(&self) -> String;
    fn presentation(&self) -> String;
}

struct Chat;
struct Perroquet;

impl Animal for Chat {
    fn nom(&self) -> String {
        "Minou".into()
    }
    fn cri(&self) -> String {
        "miaou".into()
    }
}

impl Animal for Perroquet {
    fn nom(&self) -> String {
        "Coco".into()
    }
    fn cri(&self) -> String {
        "Coco !".into()
    }
    // TODO: override presentation
}

fn main() {
    println!("{}", Chat.presentation());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat() {
        assert_eq!(Chat.presentation(), "Je suis Minou et je fais miaou");
    }

    #[test]
    fn perroquet() {
        assert_eq!(Perroquet.presentation(), "Coco ! Coco !");
    }
}
