// 🦀 structs3 — Tuple structs et syntaxe de mise à jour
//
// - Une « tuple struct » a des champs sans nom : `struct Metres(f64);`
//   Elle sert à donner un sens à un type : on ne peut plus confondre
//   des mètres et des secondes !
// - La syntaxe `..autre` copie les champs restants d'une autre instance.
//
// 1. Définis `struct Metres(f64);` et `struct Secondes(f64);`
//    (ajoute `#[derive(Debug, PartialEq, Clone, Copy)]` au-dessus de chacune).
// 2. Complète `vitesse` (en mètres par seconde).
// 3. Dans `version_pro`, crée un nouveau `Profil` identique à `base` mais
//    avec `pro: true`, en utilisant `..base`.

#[derive(Debug, Clone, PartialEq)]
struct Profil {
    pseudo: String,
    langue: String,
    pro: bool,
}

// TODO : Metres et Secondes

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
