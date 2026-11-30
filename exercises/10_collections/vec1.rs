// 🦀 vec1 — Vec<T>, le tableau dynamique
//
// `Vec<T>` est un tableau qui peut grandir : `v.push(x)`, `v.len()`, `v[i]`…
// On le crée avec `Vec::new()` ou la macro `vec![1, 2, 3]`.
//
// `doubles` renvoie un nouveau vecteur avec le double de chaque élément.
// Deux erreurs se cachent ici (lis bien les messages du compilateur).

fn doubles(v: &[i32]) -> Vec<i32> {
    let resultat = Vec::new();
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
