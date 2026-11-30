// 🦀 macros2 — Repetitions in a macro
//
// A macro can accept a variable number of arguments thanks to
// repetitions: `$( $x:expr ),*` captures a comma-separated list,
// and `$( ... )*` repeats the generated code for each element.
//
// Make `sum!()` accept any number of arguments:
//     sum!()          → 0
//     sum!(5)         → 5
//     sum!(1, 2, 3)   → 6
// Hint: `0 $( + $x )*`

macro_rules! sum {
    ($x:expr) => {
        $x
    };
}

fn main() {
    println!("{}", sum!(1, 2, 3));
}

#[cfg(test)]
mod tests {
    #[test]
    fn sums() {
        assert_eq!(sum!(), 0);
        assert_eq!(sum!(5), 5);
        assert_eq!(sum!(1, 2, 3), 6);
        assert_eq!(sum!(10, -10, 7,), 7);
    }
}
