// 🦀 boucles1 — The for loop
//
// `for i in 1..=n` goes through the numbers from 1 to n INCLUDED.
// (`1..n` stops at n - 1.)
//
// Add up all the numbers from 1 to n with a `for` loop.

fn sum_up_to(n: u32) -> u32 {
    let mut total = 0;
    // TODO: a for loop that adds each number to `total`
    total
}

fn main() {
    println!("{}", sum_up_to(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums() {
        assert_eq!(sum_up_to(1), 1);
        assert_eq!(sum_up_to(4), 10);
        assert_eq!(sum_up_to(100), 5050);
        assert_eq!(sum_up_to(0), 0);
    }
}
