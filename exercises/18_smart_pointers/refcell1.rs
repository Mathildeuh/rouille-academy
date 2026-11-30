// 🦀 refcell1 — RefCell<T> : la mutabilité intérieure
//
// Parfois, une méthode qui ne prend que `&self` doit quand même modifier
// un état interne (un cache, un journal…). `RefCell<T>` déplace la
// vérification des emprunts à l'EXÉCUTION :
//   - `cellule.borrow()`     → lecture
//   - `cellule.borrow_mut()` → écriture
//
// `Journal::noter` prend `&self` (on ne veut pas l'imposer à l'appelant),
// mais doit ajouter un message. Utilise `RefCell<Vec<String>>`.

use std::cell::RefCell;

struct Journal {
    messages: Vec<String>,
}

impl Journal {
    fn nouveau() -> Journal {
        Journal { messages: Vec::new() }
    }

    fn noter(&self, msg: &str) {
        self.messages.push(msg.to_string());
    }

    fn nombre(&self) -> usize {
        self.messages.len()
    }

    fn dernier(&self) -> Option<String> {
        self.messages.last().cloned()
    }
}

fn main() {
    let j = Journal::nouveau();
    j.noter("démarrage");
    println!("{} message(s)", j.nombre());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn journalise() {
        let j = Journal::nouveau();
        j.noter("un");
        j.noter("deux");
        assert_eq!(j.nombre(), 2);
        assert_eq!(j.dernier(), Some("deux".to_string()));
    }
}
