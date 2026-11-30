// 🦀 modules2 — use, paths and public structs (solution)

mod bank {
    pub struct Account {
        pub owner: String,
        balance: i64,
    }

    impl Account {
        pub fn open(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0 }
        }

        pub fn deposit(&mut self, amount: i64) {
            self.balance += amount;
        }

        pub fn balance(&self) -> i64 {
            self.balance
        }
    }

    pub mod teller {
        use super::Account;

        pub fn welcome_account(name: &str) -> Account {
            let mut c = Account::open(name);
            c.deposit(10);
            c
        }
    }
}

use bank::Account;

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
