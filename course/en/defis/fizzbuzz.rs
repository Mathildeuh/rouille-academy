// ⏱️ Challenge: FizzBuzz
//
// ## Task
// Write `fizzbuzz(n)`, which returns the text to print for the number `n`:
// - `"FizzBuzz"` if `n` is a multiple of 3 **and** of 5;
// - `"Fizz"` if `n` is a multiple of 3;
// - `"Buzz"` if `n` is a multiple of 5;
// - otherwise, the number itself, written as text (`"7"`).
//
// ## Examples
// ```
// fizzbuzz(7)  → "7"
// fizzbuzz(9)  → "Fizz"
// fizzbuzz(20) → "Buzz"
// fizzbuzz(45) → "FizzBuzz"
// ```
//
// ## Hint
// "n is a multiple of 3" is written `n % 3 == 0`. Test the most specific case
// (3 and 5) first, otherwise 45 would be caught by "multiple of 3".
// A number becomes text with `n.to_string()`.

fn fizzbuzz(n: u32) -> String {
    todo!()
}

fn main() {
    for i in 1..=15 {
        println!("{}", fizzbuzz(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
        assert_eq!(fizzbuzz(30), "FizzBuzz");
        assert_eq!(fizzbuzz(98), "98");
    }
}
