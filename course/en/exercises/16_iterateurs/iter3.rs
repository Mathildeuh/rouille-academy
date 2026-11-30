// 🦀 iter3 — Advanced adapters
//
// A few very handy adapters:
//   - `enumerate()`  : (index, element)
//   - `zip(other)`   : goes through two iterators side by side
//   - `take(n)`, `skip(n)`, `rev()`
//   - `max_by_key(|x| ...)`, `position(|x| ...)`, `any`, `all`
//
// Complete the three functions, each as ONE iterator chain.

/// Dot product: sum of a[i] * b[i].
fn dot_product(a: &[i32], b: &[i32]) -> i32 {
    todo!()
}

/// The longest word (the first one on a tie), or None.
fn longest_word(text: &str) -> Option<&str> {
    todo!()
}

/// The last n elements, in reverse order.
fn last_n_reversed(v: &[i32], n: usize) -> Vec<i32> {
    todo!()
}

fn main() {
    println!("{}", dot_product(&[1, 2, 3], &[4, 5, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar() {
        assert_eq!(dot_product(&[1, 2, 3], &[4, 5, 6]), 32);
        assert_eq!(dot_product(&[], &[]), 0);
    }

    #[test]
    fn picks_longer() {
        assert_eq!(longest_word("the crab loves rusting"), Some("rusting"));
        assert_eq!(longest_word("abc def"), Some("abc"));
        assert_eq!(longest_word("   "), None);
    }

    #[test]
    fn last_n() {
        assert_eq!(last_n_reversed(&[1, 2, 3, 4, 5], 2), vec![5, 4]);
        assert_eq!(last_n_reversed(&[1], 3), vec![1]);
    }
}
