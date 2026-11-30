// 🦀 types1 — Integers and floats (solution)

fn average(a: u32, b: u32, c: u32) -> f64 {
    let sum = a + b + c;
    sum as f64 / 3.0
}

fn main() {
    println!("Average: {:.2}", average(12, 15, 17));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn average_of_three() {
        assert_eq!(average(10, 10, 10), 10.0);
        assert!((average(12, 15, 17) - 14.666).abs() < 0.01);
    }
}
