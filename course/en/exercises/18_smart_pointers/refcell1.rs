// 🦀 refcell1 — RefCell<T>: interior mutability
//
// Sometimes a method that only takes `&self` still has to modify
// some internal state (a cache, a log…). `RefCell<T>` moves the
// borrow check to RUNTIME:
//   - `cellule.borrow()`     → reading
//   - `cellule.borrow_mut()` → writing
//
// `Log::note` takes `&self` (we don't want to force it on the caller),
// but must add a message. Use `RefCell<Vec<String>>`.

use std::cell::RefCell;

struct Log {
    messages: Vec<String>,
}

impl Log {
    fn new() -> Log {
        Log { messages: Vec::new() }
    }

    fn note(&self, msg: &str) {
        self.messages.push(msg.to_string());
    }

    fn number(&self) -> usize {
        self.messages.len()
    }

    fn last(&self) -> Option<String> {
        self.messages.last().cloned()
    }
}

fn main() {
    let j = Log::new();
    j.note("startup");
    println!("{} message(s)", j.number());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs() {
        let j = Log::new();
        j.note("one");
        j.note("two");
        assert_eq!(j.number(), 2);
        assert_eq!(j.last(), Some("two".to_string()));
    }
}
