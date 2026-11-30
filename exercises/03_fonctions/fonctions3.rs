// 🦀 fonctions3 — Tout est expression
//
// Un bloc `{ ... }` est une expression : il vaut sa dernière ligne.
// On peut donc écrire :
//     let y = { let x = 3; x * 2 };   // y vaut 6
//
// Écris la fonction `prix_ttc` : elle prend un prix hors taxe (f64) et un
// taux de TVA en pourcentage (f64), et renvoie le prix TTC arrondi au centime.
// Exemple : prix_ttc(10.0, 20.0) == 12.0
// Indice : pour arrondir au centime, (x * 100.0).round() / 100.0

// TODO : écris la fonction `prix_ttc` ici.

fn main() {
    println!("{}", prix_ttc(19.99, 5.5));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcul_ttc() {
        assert_eq!(prix_ttc(10.0, 20.0), 12.0);
        assert_eq!(prix_ttc(19.99, 5.5), 21.09);
        assert_eq!(prix_ttc(0.0, 20.0), 0.0);
    }
}
