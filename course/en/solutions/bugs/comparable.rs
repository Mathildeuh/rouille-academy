// Bug of the day: Greater than what? (solution)

fn max_of<T: PartialOrd>(v: &[T]) -> &T {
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
