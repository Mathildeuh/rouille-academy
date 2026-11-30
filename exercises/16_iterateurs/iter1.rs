// 🦀 iter1 — map, filter, collect
//
// Les itérateurs permettent d'enchaîner des transformations, sans boucle :
//     v.iter().filter(|x| ...).map(|x| ...).collect()
// Ils sont paresseux : rien ne se passe tant qu'on ne consomme pas
// (avec collect, sum, count…).
//
// `carres_des_pairs` renvoie les carrés des nombres PAIRS, dans l'ordre.
// Le code actuel oublie de filtrer. Écris tout en une chaîne d'itérateurs.

fn carres_des_pairs(v: &[i32]) -> Vec<i32> {
    v.iter().map(|x| x * x).collect()
}

fn main() {
    println!("{:?}", carres_des_pairs(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carres() {
        assert_eq!(carres_des_pairs(&[1, 2, 3, 4]), vec![4, 16]);
        assert_eq!(carres_des_pairs(&[-2, 5]), vec![4]);
        assert!(carres_des_pairs(&[1, 3]).is_empty());
    }
}
