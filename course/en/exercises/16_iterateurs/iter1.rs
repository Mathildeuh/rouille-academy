// 🦀 iter1 — map, filter, collect
//
// Iterators let you chain transformations, without a loop:
//     v.iter().filter(|x| ...).map(|x| ...).collect()
// They're lazy: nothing happens until you consume them
// (with collect, sum, count…).
//
// `squares_of_evens` returns the squares of the EVEN numbers, in order.
// The current code forgets to filter. Write it all as one iterator chain.

fn squares_of_evens(v: &[i32]) -> Vec<i32> {
    v.iter().map(|x| x * x).collect()
}

fn main() {
    println!("{:?}", squares_of_evens(&[1, 2, 3, 4]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares() {
        assert_eq!(squares_of_evens(&[1, 2, 3, 4]), vec![4, 16]);
        assert_eq!(squares_of_evens(&[-2, 5]), vec![4]);
        assert!(squares_of_evens(&[1, 3]).is_empty());
    }
}
