// 🦀 macros3 — Une macro pour construire une HashMap
//
// Crée la macro `dico!` qui construit une HashMap à partir de paires
// `clé => valeur` :
//     let m = dico! { "un" => 1, "deux" => 2 };
//
// Motif à capturer : `$( $k:expr => $v:expr ),* $(,)?`
// Le code généré est un BLOC qui crée une map, y insère chaque paire et la renvoie :
//     {{ let mut m = ::std::collections::HashMap::new(); $( m.insert($k, $v); )* m }}

// TODO : macro_rules! dico { ... }

fn main() {
    let m = dico! { "un" => 1, "deux" => 2 };
    println!("{:?}", m.get("deux"));
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    #[test]
    fn construit() {
        let m = dico! { "un" => 1, "deux" => 2, "trois" => 3, };
        assert_eq!(m.len(), 3);
        assert_eq!(m["deux"], 2);
        let vide: HashMap<&str, i32> = dico! {};
        assert!(vide.is_empty());
    }
}
