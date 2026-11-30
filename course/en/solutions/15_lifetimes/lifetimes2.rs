// 🦀 lifetimes2 — A struct that holds a reference (solution)

struct Excerpt<'a> {
    text: &'a str,
}

impl<'a> Excerpt<'a> {
    fn first_sentence(&self) -> &'a str {
        self.text.split('.').next().unwrap_or(self.text)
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
