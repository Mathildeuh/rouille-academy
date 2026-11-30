// 🦀 refcell1 — RefCell<T>: interior mutability (solution)

use std::cell::RefCell;

struct Log {
    messages: RefCell<Vec<String>>,
}

impl Log {
    fn new() -> Log {
        Log { messages: RefCell::new(Vec::new()) }
    }

    fn note(&self, msg: &str) {
        self.messages.borrow_mut().push(msg.to_string());
    }

    fn number(&self) -> usize {
        self.messages.borrow().len()
    }

    fn last(&self) -> Option<String> {
        self.messages.borrow().last().cloned()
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
