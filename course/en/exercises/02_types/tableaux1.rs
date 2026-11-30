// 🦀 tableaux1 — Arrays
//
// An array has a FIXED size known at compile time: [u32; 5].
// You create it with [1, 2, 3] or [0; 5] (five zeros).
//
// `podium` gets the scores of 5 players and returns the top 3,
// from largest to smallest.
// Hint: copy the array into a `mut` variable, sort it with `.sort()`,
// then take the elements from the end: t[4], t[3], t[2].

fn podium(scores: [u32; 5]) -> [u32; 3] {
    // TODO
    [0; 3]
}

fn main() {
    println!("{:?}", podium([10, 50, 20, 40, 30]));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_meilleurs() {
        assert_eq!(podium([10, 50, 20, 40, 30]), [50, 40, 30]);
        assert_eq!(podium([7, 7, 1, 7, 2]), [7, 7, 7]);
    }
}
