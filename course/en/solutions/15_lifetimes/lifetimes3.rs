// 🦀 lifetimes3 — Don't return a reference to a local (solution)

fn greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn main() {
    println!("{}", greeting("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets() {
        assert_eq!(greeting("Ferris"), "Hello, Ferris!");
    }
}
