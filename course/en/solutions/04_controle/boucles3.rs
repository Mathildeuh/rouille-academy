// 🦀 boucles3 — loop and break with a value (solution)

fn first_power_of_two_after(n: u32) -> u32 {
    let mut p = 1;
    loop {
        if p > n {
            break p;
        }
        p *= 2;
    }
}

fn main() {
    println!("{}", first_power_of_two_after(100));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powers() {
        assert_eq!(first_power_of_two_after(0), 1);
        assert_eq!(first_power_of_two_after(1), 2);
        assert_eq!(first_power_of_two_after(100), 128);
        assert_eq!(first_power_of_two_after(128), 256);
    }
}
