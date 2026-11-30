// 🦀 boucles1 — The for loop
//
// `for i in 1..=n` goes through the numbers from 1 to n INCLUDED.
// (`1..n` stops at n - 1.)
//
// Add up all the numbers from 1 to n with a `for` loop.

fn somme_jusqua(n: u32) -> u32 {
    let mut total = 0;
    // TODO: a for loop that adds each number to `total`
    total
}

fn main() {
    println!("{}", somme_jusqua(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sommes() {
        assert_eq!(somme_jusqua(1), 1);
        assert_eq!(somme_jusqua(4), 10);
        assert_eq!(somme_jusqua(100), 5050);
        assert_eq!(somme_jusqua(0), 0);
    }
}
