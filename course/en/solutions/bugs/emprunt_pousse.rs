// Bug of the day: Move over (solution)

fn add_end(words: &mut Vec<String>) -> usize {
    let n = words[0].len();
    words.push(String::from("end"));
    n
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
