// 🦀 option1 — Option : il n'y a pas de null en Rust
//
// Quand une valeur peut être absente, on utilise `Option<T>` :
//   - `Some(valeur)` s'il y a une valeur
//   - `None` sinon
// Impossible d'oublier de gérer le cas « vide » : le compilateur y veille.
//
// `premier_pair` renvoie le premier nombre pair du tableau, s'il existe.
// Le code renvoie un i32 nu alors qu'on attend un Option<i32>…

fn premier_pair(nombres: &[i32]) -> Option<i32> {
    for &n in nombres {
        if n % 2 == 0 {
            return n;
        }
    }
    0
}

fn main() {
    println!("{:?}", premier_pair(&[1, 3, 4, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve() {
        assert_eq!(premier_pair(&[1, 3, 4, 6]), Some(4));
        assert_eq!(premier_pair(&[0]), Some(0));
    }

    #[test]
    fn ne_trouve_pas() {
        assert_eq!(premier_pair(&[1, 3, 5]), None);
        assert_eq!(premier_pair(&[]), None);
    }
}
