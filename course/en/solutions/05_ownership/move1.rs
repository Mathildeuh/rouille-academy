// 🦀 move1 — Moves (solution)

fn greet(name: String) -> String {
    format!("Hi {name}!")
}

fn two_greetings() -> (String, String) {
    let name = String::from("Ferris");
    let a = greet(name.clone());
    let b = greet(name);
    (a, b)
}

fn main() {
    println!("{:?}", two_greetings());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn twice() {
        let (a, b) = two_greetings();
        assert_eq!(a, "Hi Ferris!");
        assert_eq!(b, "Hi Ferris!");
    }
}
