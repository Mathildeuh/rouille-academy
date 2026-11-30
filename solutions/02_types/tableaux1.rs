// 🦀 tableaux1 — Les tableaux (solution)

fn podium(scores: [u32; 5]) -> [u32; 3] {
    let mut t = scores;
    t.sort();
    [t[4], t[3], t[2]]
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
