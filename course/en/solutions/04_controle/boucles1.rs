// 🦀 boucles1 — The for loop (solution)

fn sum_up_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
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
