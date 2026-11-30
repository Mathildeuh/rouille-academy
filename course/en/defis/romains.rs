// ⏱️ Challenge: Roman numerals
//
// ## Task
// Write `romain_vers_entier(s)` (roman to integer), which converts a number in
// Roman numerals into an integer. Values: I=1, V=5, X=10, L=50, C=100, D=500, M=1000.
// - Usually, you add them up: `VI` = 5 + 1 = 6.
// - A symbol placed right before a bigger symbol is subtracted:
//   `IV` = 4, `XC` = 90, `CM` = 900.
// - The text is always a valid Roman number, in capitals.
//
// ## Examples
// ```
// romain_vers_entier("III")     → 3
// romain_vers_entier("IX")      → 9
// romain_vers_entier("LVIII")   → 58
// romain_vers_entier("MCMXCIV") → 1994 (M + CM + XC + IV)
// ```
//
// ## Hint
// Turn each letter into a value (`match`). Go through the values: if the
// next one is bigger, subtract the current value, otherwise add it.

fn romain_vers_entier(s: &str) -> u32 {
    todo!()
}

fn main() {
    println!("{}", romain_vers_entier("MMXXIV"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        assert_eq!(romain_vers_entier("III"), 3);
        assert_eq!(romain_vers_entier("IV"), 4);
        assert_eq!(romain_vers_entier("IX"), 9);
        assert_eq!(romain_vers_entier("LVIII"), 58);
        assert_eq!(romain_vers_entier("MCMXCIV"), 1994);
        assert_eq!(romain_vers_entier("MMXXIV"), 2024);
    }
}
