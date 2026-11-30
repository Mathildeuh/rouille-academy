// 🦀 chaines2 — Unicode et caractères
//
// Une String Rust est en UTF-8 : « é » occupe 2 octets, « 🦀 » 4 octets.
// On ne peut donc pas indexer `s[0]` ! On parcourt plutôt `s.chars()`.
//
// `capitaliser` met la première lettre en majuscule : "élan" → "Élan".
// Le code actuel essaie d'additionner un char et un &str…
// Indice : `premier.to_uppercase()` renvoie un itérateur ; on peut le
// transformer en String avec `.collect::<String>()` ou utiliser `format!`.

fn capitaliser(s: &str) -> String {
    let mut lettres = s.chars();
    match lettres.next() {
        None => String::new(),
        Some(premier) => premier + lettres.as_str(),
    }
}

fn main() {
    println!("{}", capitaliser("ferris"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capitalise() {
        assert_eq!(capitaliser("ferris"), "Ferris");
        assert_eq!(capitaliser("élan"), "Élan");
        assert_eq!(capitaliser(""), "");
        assert_eq!(capitaliser("🦀 crabe"), "🦀 crabe");
    }
}
