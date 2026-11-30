// 🦀 refcell1 — RefCell<T> (solution)

use std::cell::RefCell;

struct Journal {
    messages: RefCell<Vec<String>>,
}

impl Journal {
    fn nouveau() -> Journal {
        Journal { messages: RefCell::new(Vec::new()) }
    }

    fn noter(&self, msg: &str) {
        self.messages.borrow_mut().push(msg.to_string());
    }

    fn nombre(&self) -> usize {
        self.messages.borrow().len()
    }

    fn dernier(&self) -> Option<String> {
        self.messages.borrow().last().cloned()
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
