// Bug of the day: Nothing comes out (solution)

fn doubled(v: &[i32]) -> Vec<i32> {
    v.iter().map(|x| x * 2).collect()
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
