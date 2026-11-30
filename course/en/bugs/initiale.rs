// Bug of the day: The initial
//
// `initial` returns the first letter of the name (the name is never empty).
// This code does not compile. Fix it without touching the tests.

fn initial(name: &str) -> char {
    name[0]
}

fn main() {
    println!("{}", initial("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(initial("Ferris"), 'F');
        assert_eq!(initial("Élodie"), 'É');
    }
}
