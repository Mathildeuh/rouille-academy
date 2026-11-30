// 🦀 iter4 — Writing your own iterator
//
// Any type becomes an iterator by implementing the
// `Iterator` trait: you only need to define `type Item` and `fn next(&mut self)`.
// In return, you get map, filter, take, sum… for FREE
//
// Implement `Iterator` for `Fibonacci`: 0, 1, 1, 2, 3, 5, 8, 13…

struct Fibonacci {
    current: u64,
    next_val: u64,
}

fn fibonacci() -> Fibonacci {
    Fibonacci { current: 0, next_val: 1 }
}

// TODO: impl Iterator for Fibonacci { type Item = u64; fn next(...) }

fn main() {
    let ten: Vec<u64> = fibonacci().take(10).collect();
    println!("{ten:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_terms() {
        let v: Vec<u64> = fibonacci().take(8).collect();
        assert_eq!(v, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }

    #[test]
    fn free() {
        // The sum of the even Fibonacci numbers below 100: 0 + 2 + 8 + 34
        let s: u64 = fibonacci().take_while(|&x| x < 100).filter(|x| x % 2 == 0).sum();
        assert_eq!(s, 44);
    }
}
