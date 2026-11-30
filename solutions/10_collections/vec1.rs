// 🦀 vec1 — Vec<T> (solution)

fn doubles(v: &[i32]) -> Vec<i32> {
    let mut resultat = Vec::new();
    for x in v {
        resultat.push(x * 2);
    }
    resultat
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
