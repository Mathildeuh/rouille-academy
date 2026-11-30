// 🦀 boucles2 — while
//
// The Collatz conjecture: starting from n, if n is even divide it by 2,
// otherwise replace it with 3n + 1. Repeat until you reach 1.
//
// `collatz_steps` counts the number of steps to reach 1.
// Example: 6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1: 8 steps.
//
// The `while` loop below is almost right… but its body is empty!
// (Don't worry: if you write an infinite loop, the check stops
//  on its own after 30 seconds.)

fn collatz_steps(start: u64) -> u32 {
    let mut n = start;
    let mut steps = 0;
    while n != 1 {
        // TODO: update `n` and count the steps.
        break; // ← remove this once your loop is ready
    }
    steps
}

fn main() {
    println!("{}", collatz_steps(27));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collatz() {
        assert_eq!(collatz_steps(1), 0);
        assert_eq!(collatz_steps(6), 8);
        assert_eq!(collatz_steps(27), 111);
    }
}
