// 🦀 macros1 — macro_rules! et les fragments (solution)
//
// Bon à savoir : un fragment `expr` est traité comme un bloc indivisible.
// `carre!(2 + 1)` donne donc bien (2 + 1) * (2 + 1) = 9, contrairement aux
// macros du C où il faut entourer chaque argument de parenthèses.

macro_rules! carre {
    ($x:expr) => {
        $x * $x
    };
}

fn main() {
    println!("{}", carre!(2 + 1));
}

#[cfg(test)]
mod tests {
    #[test]
    fn carres() {
        assert_eq!(carre!(4), 16);
        assert_eq!(carre!(2 + 1), 9);
        assert_eq!(carre!(1.5), 2.25);
    }
}
