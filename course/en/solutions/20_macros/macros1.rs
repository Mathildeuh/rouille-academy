// 🦀 macros1 — macro_rules! and fragments (solution)
//
// Good to know: an `expr` fragment is treated as one indivisible block.
// So `square!(2 + 1)` does give (2 + 1) * (2 + 1) = 9, unlike C macros,
// where every argument has to be wrapped in parentheses.

macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

fn main() {
    println!("{}", square!(2 + 1));
}

#[cfg(test)]
mod tests {
    #[test]
    fn squares() {
        assert_eq!(square!(4), 16);
        assert_eq!(square!(2 + 1), 9);
        assert_eq!(square!(1.5), 2.25);
    }
}
