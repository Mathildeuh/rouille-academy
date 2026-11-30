// 🦀 slices2 — Tranches de tableau
//
// `&[T]` est une tranche de tableau : elle accepte un `&Vec<T>`,
// un `&[T; N]` ou une partie `&v[1..3]`.
//
// Écris `somme_milieu` : elle renvoie la somme des éléments en ignorant
// le premier et le dernier. Pour moins de 3 éléments, elle renvoie 0.

fn somme_milieu(v: &[i32]) -> i32 {
    // TODO
    0
}

fn main() {
    println!("{}", somme_milieu(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn milieux() {
        assert_eq!(somme_milieu(&[1, 2, 3, 4]), 5);
        assert_eq!(somme_milieu(&vec![10, 1, 1, 1, 10]), 3);
        assert_eq!(somme_milieu(&[5, 5]), 0);
        assert_eq!(somme_milieu(&[]), 0);
    }
}
