// Bug of the day: The growing list (solution)

fn double_positives(v: &mut Vec<i32>) {
    let doubled: Vec<i32> = v.iter().filter(|x| **x > 0).map(|x| x * 2).collect();
    v.extend(doubled);
}

fn main() {
    let mut v = vec![1, -2, 3];
    double_positives(&mut v);
    println!("{:?}", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        let mut v = vec![1, -2, 3];
        double_positives(&mut v);
        assert_eq!(v, vec![1, -2, 3, 2, 6]);
    }
}
