// 🦀 tests2 — Testing that code panics
//
// Sometimes you WANT a function to panic (forbidden input).
// The `#[should_panic]` attribute flips the test: it passes if the code
// panics. You can even check the message:
//     #[should_panic(expected = "part of the message")]
//
// The `division_par_zero` test fails because the function panics (on purpose).
// Add the right attribute, checking that the message contains "zéro".

fn diviser(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division par zéro interdite");
    }
    a / b
}

fn main() {
    println!("{}", diviser(10, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn division_normale() {
        assert_eq!(diviser(10, 2), 5);
    }

    #[test]
    fn division_par_zero() {
        diviser(1, 0);
    }
}
