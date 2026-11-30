// Bug of the day: The longest (solution)

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("rusty", "iron"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(longest("rusty", "iron"), "rusty");
        assert_eq!(longest("a", "bc"), "bc");
    }
}
