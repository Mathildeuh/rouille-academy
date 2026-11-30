// 🦀 refcell1 — RefCell<T>: interior mutability
//
// Sometimes a method that only takes `&self` still has to modify
// some internal state (a cache, a log…). `RefCell<T>` moves the
// borrow check to RUNTIME:
//   - `cellule.borrow()`     → reading
//   - `cellule.borrow_mut()` → writing
//
// `Journal::noter` (log, write down) takes `&self` (we don't want to force it on the caller),
// but must add a message. Use `RefCell<Vec<String>>`.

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
