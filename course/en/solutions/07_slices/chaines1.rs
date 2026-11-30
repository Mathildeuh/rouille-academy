// 🦀 chaines1 — String or &str? (solution)

fn introduce(first_name: &str, age: u32) -> String {
    format!("My name is {first_name} and I am {age} years old")
}

fn main() {
    println!("{}", introduce("Ferris", 8));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn intro() {
        assert_eq!(introduce("Ferris", 8), "My name is Ferris and I am 8 years old");
    }
}
