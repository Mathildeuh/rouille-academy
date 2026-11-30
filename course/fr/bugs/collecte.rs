// Bug du jour : Rien ne sort
//
// `doubles` renvoie une nouvelle liste où chaque nombre est multiplié par deux.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

fn doubles(v: &[i32]) -> Vec<i32> {
    v.iter().map(|x| x * 2)
}

fn main() {
    println!("{:?}", doubles(&[1, 2, 3]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(doubles(&[1, 2, 3]), vec![2, 4, 6]);
        assert_eq!(doubles(&[]), Vec::<i32>::new());
    }
}
