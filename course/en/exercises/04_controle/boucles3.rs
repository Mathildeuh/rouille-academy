// 🦀 boucles3 — loop and break with a value
//
// `loop` loops forever… unless you leave it with `break`.
// Special feature: `break value;` turns the loop into an expression!
//     let x = loop { ...; break 42; };
//
// `first_power_of_two_after(n)` returns the smallest power
// of 2 strictly greater than n. Use `loop` and `break p`.

fn first_power_of_two_after(n: u32) -> u32 {
    let mut p = 1;
    let result = loop {
        // TODO: if p > n, leave the loop with the value p.
        //       otherwise, double p.
        break 0;
    };
    result
}

fn main() {
    println!("{}", first_power_of_two_after(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powers() {
        assert_eq!(first_power_of_two_after(0), 1);
        assert_eq!(first_power_of_two_after(1), 2);
        assert_eq!(first_power_of_two_after(100), 128);
        assert_eq!(first_power_of_two_after(128), 256);
    }
}
