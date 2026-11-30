// 🦀 lifetimes2 — A struct that holds a reference
//
// A struct that stores a reference must declare its lifetime:
//     struct Extrait<'a> { texte: &'a str }
// ("an Extrait (excerpt) can't live longer than the text it quotes")
// The impl block too: `impl<'a> Extrait<'a> { ... }`
//
// Add the lifetimes needed, then complete `premiere_phrase` (first sentence)
// (everything before the first '.', or the whole text).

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
