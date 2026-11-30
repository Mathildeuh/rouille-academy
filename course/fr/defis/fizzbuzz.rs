// ⏱️ Défi : FizzBuzz
//
// ## Énoncé
// Écris `fizzbuzz(n)`, qui renvoie le texte à afficher pour le nombre `n` :
// - `"FizzBuzz"` si `n` est un multiple de 3 **et** de 5 ;
// - `"Fizz"` si `n` est un multiple de 3 ;
// - `"Buzz"` si `n` est un multiple de 5 ;
// - sinon, le nombre lui-même, écrit en texte (`"7"`).
//
// ## Exemples
// ```
// fizzbuzz(7)  → "7"
// fizzbuzz(9)  → "Fizz"
// fizzbuzz(20) → "Buzz"
// fizzbuzz(45) → "FizzBuzz"
// ```
//
// ## Piste
// « n est un multiple de 3 » s'écrit `n % 3 == 0`. Teste le cas le plus précis
// (3 et 5) en premier, sinon 45 serait attrapé par « multiple de 3 ».
// Un nombre devient du texte avec `n.to_string()`.

fn fizzbuzz(n: u32) -> String {
    todo!()
}

fn main() {
    for i in 1..=15 {
        println!("{}", fizzbuzz(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
        assert_eq!(fizzbuzz(30), "FizzBuzz");
        assert_eq!(fizzbuzz(98), "98");
    }
}
