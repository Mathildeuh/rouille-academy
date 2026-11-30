// Bug of the day: Nothing comes out
//
// `doubled` returns a new list where every number is multiplied by two.
// This code does not compile. Fix it without touching the tests.

fn doubled(v: &[i32]) -> Vec<i32> {
    v.iter().map(|x| x * 2)
}

fn main() {
    println!("{:?}", doubled(&[1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(doubled(&[1, 2, 3]), vec![2, 4, 6]);
        assert_eq!(doubled(&[]), Vec::<i32>::new());
    }
}
