// Bug of the day: The average
//
// `average` returns the average of the marks, decimals included.
// This code does not compile. Fix it without touching the tests.

fn average(marks: &[u32]) -> f64 {
    let total: u32 = marks.iter().sum();
    total / marks.len()
}

fn main() {
    println!("{}", average(&[12, 15, 9]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(average(&[10, 15, 20]), 15.0);
        assert_eq!(average(&[1, 2]), 1.5);
    }
}
