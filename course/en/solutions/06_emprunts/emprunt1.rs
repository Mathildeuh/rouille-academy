// 🦀 emprunt1 — Borrowing with & (solution)

fn length(s: &str) -> usize {
    s.chars().count()
}

fn measure() -> (usize, String) {
    let word = String::from("rusting");
    let n = length(&word);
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
