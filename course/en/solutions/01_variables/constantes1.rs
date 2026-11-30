// 🦀 constantes1 — Constants (solution)

const SECONDS_PER_MINUTE: u32 = 60;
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
