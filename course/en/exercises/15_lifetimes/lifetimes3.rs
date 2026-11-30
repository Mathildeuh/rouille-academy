// 🦀 lifetimes3 — Don't return a reference to a local
//
// This function builds a String then returns a reference to it…
// but the String is destroyed at the end of the function! The reference
// would point to nothing: Rust refuses (and that's a good thing).
//
// Here, no lifetime can save the day: you have to return
// the value itself. Fix the signature.

fn greeting(name: &str) -> &str {
    let s = format!("Hello, {name}!");
    &s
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
