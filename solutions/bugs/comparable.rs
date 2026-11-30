// Bug du jour : Plus grand que quoi ? (solution)

fn le_max<T: PartialOrd>(v: &[T]) -> &T {
    let mut m = &v[0];
    for x in v {
        if x > m {
            m = x;
        }
    }
    m
}

fn main() {
    println!("{}", le_max(&[3, 9, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(*le_max(&[3, 9, 4]), 9);
        assert_eq!(*le_max(&["crabe", "rouille", "fer"]), "rouille");
    }
}
