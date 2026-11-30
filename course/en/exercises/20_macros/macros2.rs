// 🦀 macros2 — Repetitions in a macro
//
// A macro can accept a variable number of arguments thanks to
// repetitions: `$( $x:expr ),*` captures a comma-separated list,
// and `$( ... )*` repeats the generated code for each element.
//
// Make `somme!()` (sum) accept any number of arguments:
//     somme!()          → 0
//     somme!(5)         → 5
//     somme!(1, 2, 3)   → 6
// Hint: `0 $( + $x )*`

macro_rules! somme {
    ($x:expr) => {
        $x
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
