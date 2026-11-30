// 🦀 tests2 — Tester qu'un code panique (solution)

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
    #[should_panic(expected = "zéro")]
    fn division_par_zero() {
        diviser(1, 0);
    }
}
