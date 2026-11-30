// 🦀 traits2 — Méthodes par défaut (solution)

trait Animal {
    fn nom(&self) -> String;
    fn cri(&self) -> String;
    fn presentation(&self) -> String {
        format!("Je suis {} et je fais {}", self.nom(), self.cri())
    }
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
    fn presentation(&self) -> String {
        format!("{} {}", self.cri(), self.cri())
    }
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
