// Bug of the day: The initial (solution)

fn initial(name: &str) -> char {
    name.chars().next().unwrap()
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
