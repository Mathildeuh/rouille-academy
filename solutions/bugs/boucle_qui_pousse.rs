// Bug du jour : La liste qui grandit (solution)

fn double_les_positifs(v: &mut Vec<i32>) {
    let doubles: Vec<i32> = v.iter().filter(|x| **x > 0).map(|x| x * 2).collect();
    v.extend(doubles);
}

fn main() {
    let mut v = vec![1, -2, 3];
    double_les_positifs(&mut v);
    println!("{:?}", v);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        let mut v = vec![1, -2, 3];
        double_les_positifs(&mut v);
        assert_eq!(v, vec![1, -2, 3, 2, 6]);
    }
}
