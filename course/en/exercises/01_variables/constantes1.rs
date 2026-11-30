// 🦀 constantes1 — Constants
//
// A constant is declared with `const`, in CAPITALS, and its type
// must ALWAYS be written explicitly. One is missing here!

const SECONDS_PER_MINUTE = 60;
const MINUTES_PER_HOUR: u32 = 60;

fn seconds_in(hours: u32) -> u32 {
    hours * MINUTES_PER_HOUR * SECONDS_PER_MINUTE
}

fn main() {
    println!("A day lasts {} seconds", seconds_in(24));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_hour() {
        assert_eq!(seconds_in(1), 3600);
        assert_eq!(seconds_in(24), 86_400);
    }
}
