// 🦀 emprunt1 — Borrowing with &
//
// Rather than giving a value away (move), you can LEND it with a
// `&` reference. The function can read it, then the owner gets it back.
//
// Change `length` so it BORROWS the string instead of taking it.
// Don't use clone(): that would be cheating!

fn length(s: String) -> usize {
    s.chars().count()
}

fn measure() -> (usize, String) {
    let word = String::from("rusting");
    let n = length(word);
    (n, word)
}

fn main() {
    println!("{:?}", measure());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measure_and_keep() {
        assert_eq!(measure(), (7, String::from("rusting")));
        assert_eq!(length(&String::from("été")), 3);
    }
}
