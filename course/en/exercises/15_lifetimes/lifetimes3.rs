// 🦀 lifetimes3 — Don't return a reference to a local
//
// This function builds a String then returns a reference to it…
// but the String is destroyed at the end of the function! The reference
// would point to nothing: Rust refuses (and that's a good thing).
//
// Here, no lifetime can save the day: you have to return
// the value itself. Fix the signature.

fn salutation(nom: &str) -> &str {
    let s = format!("Bonjour, {nom} !");
    &s
}

fn main() {
    println!("{}", salutation("Ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn salue() {
        assert_eq!(salutation("Ferris"), "Bonjour, Ferris !");
    }
}
