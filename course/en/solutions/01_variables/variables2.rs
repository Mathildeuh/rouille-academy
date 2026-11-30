// 🦀 variables2 — Mutability (solution)

fn count_to_three() -> u32 {
    let mut counter = 0;
    counter += 1;
    counter += 1;
    counter += 1;
    counter
}

fn main() {
    println!("{}", count_to_three());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_three_times() {
        assert_eq!(count_to_three(), 3);
    }
}
