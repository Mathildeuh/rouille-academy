// 🦀 option1 — Option: there's no null in Rust
//
// When a value may be missing, you use `Option<T>`:
//   - `Some(value)` if there is a value
//   - `None` otherwise
// You can't forget to handle the "empty" case: the compiler makes sure.
//
// `premier_pair` returns the first even number of the array, if there is one.
// The code returns a bare i32 while an Option<i32> is expected…

fn premier_pair(nombres: &[i32]) -> Option<i32> {
    for &n in nombres {
        if n % 2 == 0 {
            return n;
        }
    }
    0
}

fn main() {
    println!("{:?}", premier_pair(&[1, 3, 4, 6]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trouve() {
        assert_eq!(premier_pair(&[1, 3, 4, 6]), Some(4));
        assert_eq!(premier_pair(&[0]), Some(0));
    }

    #[test]
    fn ne_trouve_pas() {
        assert_eq!(premier_pair(&[1, 3, 5]), None);
        assert_eq!(premier_pair(&[]), None);
    }
}
