// 🦀 lifetimes2 — Une struct qui contient une référence
//
// Une struct qui stocke une référence doit déclarer sa lifetime :
//     struct Extrait<'a> { texte: &'a str }
// (« un Extrait ne peut pas vivre plus longtemps que le texte qu'il cite »)
// Le bloc impl aussi : `impl<'a> Extrait<'a> { ... }`
//
// Ajoute les lifetimes nécessaires, puis complète `premiere_phrase`
// (tout ce qui précède le premier '.', ou le texte entier).

struct Extrait {
    texte: &str,
}

impl Extrait {
    fn premiere_phrase(&self) -> &str {
        todo!()
    }
}

fn main() {
    let roman = String::from("Il était une fois un crabe. Il aimait Rust.");
    let e = Extrait { texte: &roman };
    println!("{}", e.premiere_phrase());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrase() {
        let roman = String::from("Il était une fois un crabe. Il aimait Rust.");
        let e = Extrait { texte: &roman };
        assert_eq!(e.premiere_phrase(), "Il était une fois un crabe");
        assert_eq!(Extrait { texte: "sans point" }.premiere_phrase(), "sans point");
    }
}
