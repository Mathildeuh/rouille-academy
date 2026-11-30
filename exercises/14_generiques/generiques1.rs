// 🦀 generiques1 — Fonctions génériques et contraintes
//
// Une fonction générique marche pour plusieurs types : `fn f<T>(x: T)`.
// Mais Rust doit savoir ce que T sait faire ! On l'indique avec des
// contraintes de trait : `fn f<T: PartialOrd + Copy>(x: T)`.
//
// `plus_grand` doit marcher avec des entiers, des flottants et des char.
// Ajoute les bonnes contraintes (le compilateur te dira lesquelles).

fn plus_grand<T>(liste: &[T]) -> T {
    let mut max = liste[0];
    for &x in liste {
        if x > max {
            max = x;
        }
    }
    max
}

fn main() {
    println!("{}", plus_grand(&[3, 7, 2]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entiers() {
        assert_eq!(plus_grand(&[3, 7, 2]), 7);
    }

    #[test]
    fn flottants_et_chars() {
        assert_eq!(plus_grand(&[1.5, -2.0, 0.3]), 1.5);
        assert_eq!(plus_grand(&['r', 'u', 's', 't']), 'u');
    }
}
