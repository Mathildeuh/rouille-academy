// 🦀 generiques1 — Generic functions and bounds
//
// A generic function works for several types: `fn f<T>(x: T)`.
// But Rust must know what T can do! You say so with
// trait bounds: `fn f<T: PartialOrd + Copy>(x: T)`.
//
// `plus_grand` (largest) must work with integers, floats and chars.
// Add the right bounds (the compiler will tell you which).

fn plus_grand<T>(liste: &[T]) -> T {
    let mut max = liste[0];
    for &x in liste {
        if x > max {
            max = x;
        }
    }
    max
}

fn main() {
    println!("{}", plus_grand(&[3, 7, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entiers() {
        assert_eq!(plus_grand(&[3, 7, 2]), 7);
    }

    #[test]
    fn flottants_et_chars() {
        assert_eq!(plus_grand(&[1.5, -2.0, 0.3]), 1.5);
        assert_eq!(plus_grand(&['r', 'u', 's', 't']), 'u');
    }
}
