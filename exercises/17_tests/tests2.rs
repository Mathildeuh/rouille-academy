// 🦀 tests2 — Tester qu'un code panique
//
// Parfois, on VEUT qu'une fonction panique (entrée interdite).
// L'attribut `#[should_panic]` inverse le test : il réussit si le code
// panique. On peut même vérifier le message :
//     #[should_panic(expected = "morceau du message")]
//
// Le test `division_par_zero` échoue car la fonction panique (exprès).
// Ajoute le bon attribut, en vérifiant que le message contient "zéro".

fn diviser(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division par zéro interdite");
    }
    a / b
}

fn main() {
    println!("{}", diviser(10, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_normale() {
        assert_eq!(diviser(10, 2), 5);
    }

    #[test]
    fn division_par_zero() {
        diviser(1, 0);
    }
}
