// 🦀 tests2 — Testing that code panics (solution)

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
    #[should_panic(expected = "zero")]
    fn division_by_zero() {
        divide(1, 0);
    }
}
