// 🦀 structs3 — Tuple structs and update syntax
//
// - A "tuple struct" has unnamed fields: `struct Metres(f64);`
//   It gives meaning to a type: you can't mix up
//   metres and seconds anymore!
// - The `..other` syntax copies the remaining fields from another instance.
//
// 1. Define `struct Metres(f64);` and `struct Secondes(f64);`
//    (add `#[derive(Debug, PartialEq, Clone, Copy)]` above each one).
// 2. Complete `vitesse` (speed, in metres per second).
// 3. In `version_pro`, create a new `Profil` identical to `base` but
//    with `pro: true`, using `..base`.

#[derive(Debug, Clone, PartialEq)]
struct Profil {
    pseudo: String,
    langue: String,
    pro: bool,
}

// TODO: Metres and Secondes

fn vitesse(d: Metres, t: Secondes) -> f64 {
    todo!()
}

fn version_pro(base: Profil) -> Profil {
    todo!()
}

fn main() {
    println!("{}", vitesse(Metres(100.0), Secondes(9.58)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcule_vitesse() {
        assert_eq!(vitesse(Metres(100.0), Secondes(10.0)), 10.0);
    }

    #[test]
    fn passe_pro() {
        let base = Profil { pseudo: "ferris".into(), langue: "fr".into(), pro: false };
        let p = version_pro(base.clone());
        assert_eq!(p, Profil { pro: true, ..base });
    }
}
