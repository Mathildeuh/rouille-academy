// 🦀 boucles2 — while
//
// The Collatz conjecture: starting from n, if n is even divide it by 2,
// otherwise replace it with 3n + 1. Repeat until you reach 1.
//
// `etapes_syracuse` counts the number of steps to reach 1.
// Example: 6 → 3 → 10 → 5 → 16 → 8 → 4 → 2 → 1: 8 steps.
//
// The `while` loop below is almost right… but its body is empty!
// (Don't worry: if you write an infinite loop, the check stops
//  on its own after 30 seconds.)

fn etapes_syracuse(depart: u64) -> u32 {
    let mut n = depart;
    let mut etapes = 0;
    while n != 1 {
        // TODO: update `n` and count the steps.
        break; // ← remove this once your loop is ready
    }
    etapes
}

fn main() {
    println!("{}", etapes_syracuse(27));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syracuse() {
        assert_eq!(etapes_syracuse(1), 0);
        assert_eq!(etapes_syracuse(6), 8);
        assert_eq!(etapes_syracuse(27), 111);
    }
}
