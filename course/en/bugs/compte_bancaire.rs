// Bug of the day: The deposit
//
// `deposit` adds the amount to the account balance.
// This code does not compile. Fix it without touching the tests.

struct Account {
    balance: u32,
}

impl Account {
    fn deposit(&self, amount: u32) {
        self.balance += amount;
    }
}

fn main() {
    let mut c = Account { balance: 10 };
    c.deposit(5);
    println!("{}", c.balance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        let mut c = Account { balance: 10 };
        c.deposit(5);
        c.deposit(1);
        assert_eq!(c.balance, 16);
    }
}
