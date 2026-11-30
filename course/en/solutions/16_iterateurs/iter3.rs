// 🦀 iter3 — Advanced adapters (solution)

/// Dot product: sum of a[i] * b[i].
fn dot_product(a: &[i32], b: &[i32]) -> i32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The longest word (the first one on a tie), or None.
fn longest_word(text: &str) -> Option<&str> {
    // max_by_key keeps the LAST maximum, so we go through it backwards.
    text.split_whitespace().rev().max_by_key(|m| m.chars().count())
}

/// The last n elements, in reverse order.
fn last_n_reversed(v: &[i32], n: usize) -> Vec<i32> {
    v.iter().rev().take(n).copied().collect()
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
