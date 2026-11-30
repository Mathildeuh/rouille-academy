// 🦀 move1 — Moves
//
// A `String` has ONE SINGLE owner. When you pass it to a function
// that takes `String`, you GIVE it the string: it is "moved"
// and the old variable can't be used anymore.
//
// Make this code compile WITHOUT changing `greet`: the simplest solution
// here is to clone the string for the first call.

fn greet(name: String) -> String {
    format!("Hi {name}!")
}

fn two_greetings() -> (String, String) {
    let name = String::from("Ferris");
    let a = greet(name);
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
