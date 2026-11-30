// Bug of the day: Already gone
//
// `both` returns the name as is and its upper-case version.
// This code does not compile. Fix it without touching the tests.

fn shout(s: String) -> String {
    s.to_uppercase()
}

fn both(name: String) -> (String, String) {
    let loud = shout(name);
    (name, loud)
}

fn main() {
    println!("{:?}", both(String::from("ferris")));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(both(String::from("rust")), (String::from("rust"), String::from("RUST")));
    }
}
