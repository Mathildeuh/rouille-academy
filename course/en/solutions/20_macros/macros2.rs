// 🦀 macros2 — Repetitions in a macro (solution)

macro_rules! sum {
    ( $( $x:expr ),* $(,)? ) => {
        0 $( + $x )*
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
