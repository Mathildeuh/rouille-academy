// 🦀 variables1 — Declaring a variable (solution)

fn the_answer() -> i32 {
    let x = 40;
    x + 2
}

fn main() {
    println!("The answer is {}", the_answer());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_42() {
        assert_eq!(the_answer(), 42);
    }
}
