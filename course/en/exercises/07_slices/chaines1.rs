// 🦀 chaines1 — String or &str?
//
// - `String`: a string that OWNS its text (on the heap), can change.
// - `&str`  : a (borrowed) view on some text, for example a literal "abc".
//
// The `introduce` function must return a NEW string, so a String.
// Fix it. Hints: `format!`, `.to_string()`, `String::from`.

fn introduce(first_name: &str, age: u32) -> &str {
    "My name is " + first_name + " and I am " + age + " years old"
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
