// 🦀 modules2 — use, paths and public structs
//
// - `use path::to::Item;` saves you from repeating the full path.
// - `super::` means the parent module, `crate::` the crate root.
// - A `pub` struct doesn't necessarily have public fields: each field
//   must be marked `pub` separately!
//
// 1. Add a `use` so you can write `Account::open(...)` in main.
// 2. Make public what needs to be (but `balance` stays private:
//    it's only read through the `balance()` method).
// 3. In `bank::teller`, use `super::` to reach `Account`.

mod bank {
    struct Account {
        owner: String,
        balance: i64,
    }

    impl Account {
        fn open(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0 }
        }

        fn deposit(&mut self, amount: i64) {
            self.balance += amount;
        }

        fn balance(&self) -> i64 {
            self.balance
        }
    }

    mod teller {
        fn welcome_account(name: &str) -> Account {
            let mut c = Account::open(name);
            c.deposit(10);
            c
        }
    }
}

fn main() {
    let mut c = Account::open("Ferris");
    c.deposit(100);
    println!("{} has {} €", c.owner, c.balance());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposits() {
        let mut c = Account::open("Ferris");
        c.deposit(100);
        c.deposit(-30);
        assert_eq!(c.balance(), 70);
        assert_eq!(c.owner, "Ferris");
    }

    #[test]
    fn welcome() {
        let c = bank::teller::welcome_account("Léa");
        assert_eq!(c.balance(), 10);
    }
}
