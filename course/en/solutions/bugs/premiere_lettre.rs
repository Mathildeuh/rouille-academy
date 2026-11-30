// Bug of the day: First letter (solution)

fn first_letter(word: &str) -> Option<char> {
    word.chars().next()
}

fn main() {
    println!("{:?}", first_letter("crab"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(first_letter("crab"), Some('c'));
        assert_eq!(first_letter(""), None);
    }
}
