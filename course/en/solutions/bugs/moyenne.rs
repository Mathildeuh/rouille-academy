// Bug of the day: The average (solution)

fn average(marks: &[u32]) -> f64 {
    let total: u32 = marks.iter().sum();
    total as f64 / marks.len() as f64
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
