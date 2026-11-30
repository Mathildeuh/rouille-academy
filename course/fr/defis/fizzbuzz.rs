// ⏱️ Défi : FizzBuzz
//
// Renvoie "Fizz" pour les multiples de 3, "Buzz" pour les multiples de 5,
// "FizzBuzz" pour les multiples des deux, et le nombre sinon.

fn fizzbuzz(n: u32) -> String {
    todo!()
}

fn main() {
    for i in 1..=15 {
        println!("{}", fizzbuzz(i));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cas() {
        assert_eq!(fizzbuzz(1), "1");
        assert_eq!(fizzbuzz(3), "Fizz");
        assert_eq!(fizzbuzz(10), "Buzz");
        assert_eq!(fizzbuzz(30), "FizzBuzz");
        assert_eq!(fizzbuzz(98), "98");
    }
}
