// Bug of the day: Lost reference (solution)

fn largest(v: &[i32]) -> &i32 {
    v.iter().max().unwrap()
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
