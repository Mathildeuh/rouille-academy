// 🦀 lifetimes2 — Une struct qui contient une référence (solution)

struct Extrait<'a> {
    texte: &'a str,
}

impl<'a> Extrait<'a> {
    fn premiere_phrase(&self) -> &'a str {
        self.texte.split('.').next().unwrap_or(self.texte)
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
