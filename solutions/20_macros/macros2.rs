// 🦀 macros2 — Répétitions dans une macro (solution)

macro_rules! somme {
    ( $( $x:expr ),* $(,)? ) => {
        0 $( + $x )*
    };
}

fn main() {
    println!("{}", somme!(1, 2, 3));
}

#[cfg(test)]
mod tests {
    #[test]
    fn sommes() {
        assert_eq!(somme!(), 0);
        assert_eq!(somme!(5), 5);
        assert_eq!(somme!(1, 2, 3), 6);
        assert_eq!(somme!(10, -10, 7,), 7);
    }
}
