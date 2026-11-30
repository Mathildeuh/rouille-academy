// Bug of the day: Hello (solution)

fn greet(name: &str) -> String {
    format!("Hello, {name}")
}

fn main() {
    println!("{}", greet("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(greet("Ferris"), "Hello, Ferris");
    }
}
