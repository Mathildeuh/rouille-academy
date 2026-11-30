// 🦀 tests2 — Testing that code panics
//
// Sometimes you WANT a function to panic (forbidden input).
// The `#[should_panic]` attribute flips the test: it passes if the code
// panics. You can even check the message:
//     #[should_panic(expected = "part of the message")]
//
// The `division_by_zero` test fails because the function panics (on purpose).
// Add the right attribute, checking that the message contains "zero".

fn divide(a: i32, b: i32) -> i32 {
    if b == 0 {
        panic!("division by zero is forbidden");
    }
    a / b
}

fn main() {
    println!("{}", divide(10, 2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_division() {
        assert_eq!(divide(10, 2), 5);
    }

    #[test]
    fn division_by_zero() {
        divide(1, 0);
    }
}
