// 🦀 traits2 — Méthodes par défaut
//
// Un trait peut fournir une implémentation PAR DÉFAUT d'une méthode,
// souvent construite à partir des méthodes obligatoires.
//
// 1. Dans le trait `Animal`, donne à `presentation` une implémentation par
//    défaut qui renvoie "Je suis {nom} et je fais {cri}".
// 2. `Chat` utilise la version par défaut.
// 3. `Perroquet` redéfinit `presentation` : il répète son cri deux fois :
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
    // TODO : redéfinis presentation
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
