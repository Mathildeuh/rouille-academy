// Bug of the day: Greater than what?
//
// `max_of` returns the largest item in the list, whatever its type.
// This code does not compile. Fix it without touching the tests.

fn max_of<T>(v: &[T]) -> &T {
    let mut m = &v[0];
    for x in v {
        if x > m {
            m = x;
        }
    }
    m
}

fn main() {
    println!("{}", max_of(&[3, 9, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(*max_of(&[3, 9, 4]), 9);
        assert_eq!(*max_of(&["crab", "rust", "iron"]), "rust");
    }
}
