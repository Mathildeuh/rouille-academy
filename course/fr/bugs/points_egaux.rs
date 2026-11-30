// Bug du jour : Au même endroit
//
// `meme_endroit` dit si deux points ont les mêmes coordonnées.
// Ce code ne compile pas. Répare-le sans toucher aux tests.

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

fn meme_endroit(a: &Point, b: &Point) -> bool {
    a == b
}

fn main() {
    println!("{}", meme_endroit(&Point { x: 1, y: 2 }, &Point { x: 1, y: 2 }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert!(meme_endroit(&Point { x: 1, y: 2 }, &Point { x: 1, y: 2 }));
        assert!(!meme_endroit(&Point { x: 1, y: 2 }, &Point { x: 1, y: 3 }));
    }
}
