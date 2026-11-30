// Bug of the day: Lost reference
//
// `largest` returns a reference to the largest number in the list.
// This code does not compile. Fix it without touching the tests.

fn largest(v: &[i32]) -> &i32 {
    let max = *v.iter().max().unwrap();
    &max
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(*largest(&[3, 9, 4]), 9);
        assert_eq!(*largest(&[-1]), -1);
    }
}
