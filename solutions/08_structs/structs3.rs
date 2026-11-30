// 🦀 structs3 — Tuple structs et syntaxe de mise à jour (solution)

#[derive(Debug, Clone, PartialEq)]
struct Profil {
    pseudo: String,
    langue: String,
    pro: bool,
}

#[derive(Debug, PartialEq, Clone, Copy)]
struct Metres(f64);

#[derive(Debug, PartialEq, Clone, Copy)]
struct Secondes(f64);

fn vitesse(d: Metres, t: Secondes) -> f64 {
    d.0 / t.0
}

fn version_pro(base: Profil) -> Profil {
    Profil { pro: true, ..base }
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
