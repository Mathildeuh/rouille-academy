// 🦀 threads1 — Lancer des threads
//
// `std::thread::spawn(closure)` lance la closure dans un nouveau thread et
// renvoie un `JoinHandle`. `handle.join()` attend la fin du thread et
// récupère sa valeur de retour.
//
// Chaque thread calcule la somme d'un morceau du travail.
// Problème : la closure emprunte `debut`, une variable locale de la boucle…
// Le thread pourrait vivre plus longtemps qu'elle ! (Indice : un mot-clé.)
// Ensuite, récupère les résultats avec join().

use std::thread;

fn somme_parallele() -> u64 {
    let mut handles = Vec::new();
    for i in 0..4u64 {
        let debut = i * 1000 + 1;
        let handle = thread::spawn(|| (debut..debut + 1000).sum::<u64>());
        handles.push(handle);
    }
    let mut total = 0;
    for h in handles {
        // TODO : ajoute le résultat du thread à `total`
    }
    total
}

fn main() {
    println!("{}", somme_parallele());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn somme_de_1_a_4000() {
        assert_eq!(somme_parallele(), 4000 * 4001 / 2);
    }
}
