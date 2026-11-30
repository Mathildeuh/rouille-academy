// 🦀 variables2 — Mutability
//
// By default, a Rust variable is IMMUTABLE: it can't be changed.
// Yet this counter wants to change value… Fix the declaration.

fn count_to_three() -> u32 {
    let counter = 0;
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
