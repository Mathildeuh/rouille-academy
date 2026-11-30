// 🦀 iter4 — Writing your own iterator (solution)

struct Fibonacci {
    current: u64,
    next_val: u64,
}

fn fibonacci() -> Fibonacci {
    Fibonacci { current: 0, next_val: 1 }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let value = self.current;
        self.current = self.next_val;
        self.next_val += value;
        Some(value)
    }
}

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
        let s: u64 = fibonacci().take_while(|&x| x < 100).filter(|x| x % 2 == 0).sum();
        assert_eq!(s, 44);
    }
}
