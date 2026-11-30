// Bug du jour : Que les pairs (solution)

fn somme_paire(nombres: &[i32]) -> i32 {
    let mut total = 0;
    for n in nombres {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
}

fn main() {
    println!("{}", somme_paire(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(somme_paire(&[1, 2, 3, 4]), 6);
        assert_eq!(somme_paire(&[]), 0);
    }
}
