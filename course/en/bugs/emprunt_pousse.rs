// Bug of the day: Move over
//
// `add_end` adds the word "end" and returns the length of the first word.
// This code does not compile. Fix it without touching the tests.

fn add_end(words: &mut Vec<String>) -> usize {
    let first = &words[0];
    words.push(String::from("end"));
    first.len()
}

fn main() {
    let mut words = vec![String::from("crabs")];
    println!("{}", add_end(&mut words));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        let mut v = vec![String::from("crabs")];
        assert_eq!(add_end(&mut v), 5);
        assert_eq!(v, ["crabs", "end"]);
    }
}
