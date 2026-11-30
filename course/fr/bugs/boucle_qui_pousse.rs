// Bug du jour : La liste qui grandit
//
// `double_les_positifs` ajoute à la fin de la liste le double de chaque nombre positif.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn double_les_positifs(v: &mut Vec<i32>) {
    for x in v.iter() {
        if *x > 0 {
            v.push(*x * 2);
        }
    }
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
