// 🦀 generiques1 — Generic functions and bounds
//
// A generic function works for several types: `fn f<T>(x: T)`.
// But Rust must know what T can do! You say so with
// trait bounds: `fn f<T: PartialOrd + Copy>(x: T)`.
//
// `largest` must work with integers, floats and chars.
// Add the right bounds (the compiler will tell you which).

fn largest<T>(list: &[T]) -> T {
    let mut max = list[0];
    for &x in list {
        if x > max {
            max = x;
        }
    }
    max
}

fn main() {
    println!("{}", largest(&[3, 7, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers() {
        assert_eq!(largest(&[3, 7, 2]), 7);
    }

    #[test]
    fn floats_and_chars() {
        assert_eq!(largest(&[1.5, -2.0, 0.3]), 1.5);
        assert_eq!(largest(&['r', 'u', 's', 't']), 'u');
    }
}
