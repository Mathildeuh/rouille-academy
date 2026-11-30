// Bug of the day: The growing list
//
// `double_positives` appends the double of every positive number to the end of the list.
// This code does not compile. Fix it without touching the tests.

fn double_positives(v: &mut Vec<i32>) {
    for x in v.iter() {
        if *x > 0 {
            v.push(*x * 2);
        }
    }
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
