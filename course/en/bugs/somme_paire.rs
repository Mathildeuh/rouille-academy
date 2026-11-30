// Bug of the day: Evens only
//
// `sum_even` adds up the even numbers in the list.
// This code does not compile. Fix it without touching the tests.

fn sum_even(numbers: &[i32]) -> i32 {
    let total = 0;
    for n in numbers {
        if n % 2 == 0 {
            total += n;
        }
    }
    total
}

fn main() {
    println!("{}", sum_even(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(sum_even(&[1, 2, 3, 4]), 6);
        assert_eq!(sum_even(&[]), 0);
    }
}
