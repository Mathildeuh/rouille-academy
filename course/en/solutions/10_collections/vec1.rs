// 🦀 vec1 — Vec<T>, the growable array (solution)

fn doubles(v: &[i32]) -> Vec<i32> {
    let mut result = Vec::new();
    for x in v {
        result.push(x * 2);
    }
    result
}

fn main() {
    println!("{:?}", doubles(&[1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn double() {
        assert_eq!(doubles(&[1, 2, 3]), vec![2, 4, 6]);
        assert_eq!(doubles(&[]), Vec::<i32>::new());
    }
}
