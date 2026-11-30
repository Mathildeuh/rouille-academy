// 🦀 lifetimes2 — A struct that holds a reference
//
// A struct that stores a reference must declare its lifetime:
//     struct Excerpt<'a> { text: &'a str }
// ("an Extrait (excerpt) can't live longer than the text it quotes")
// The impl block too: `impl<'a> Excerpt<'a> { ... }`
//
// Add the lifetimes needed, then complete `first_sentence`
// (everything before the first '.', or the whole text).

struct Excerpt {
    text: &str,
}

impl Excerpt {
    fn first_sentence(&self) -> &str {
        todo!()
    }
}

fn main() {
    let roman = String::from("Once upon a time there was a crab. It loved Rust.");
    let e = Excerpt { text: &roman };
    println!("{}", e.first_sentence());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentence() {
        let roman = String::from("Once upon a time there was a crab. It loved Rust.");
        let e = Excerpt { text: &roman };
        assert_eq!(e.first_sentence(), "Once upon a time there was a crab");
        assert_eq!(Excerpt { text: "no period" }.first_sentence(), "no period");
    }
}
