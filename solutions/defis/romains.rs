fn valeur(c: char) -> u32 {
    match c {
        'I' => 1,
        'V' => 5,
        'X' => 10,
        'L' => 50,
        'C' => 100,
        'D' => 500,
        'M' => 1000,
        _ => 0,
    }
}

fn romain_vers_entier(s: &str) -> u32 {
    let v: Vec<u32> = s.chars().map(valeur).collect();
    let mut total = 0;
    for i in 0..v.len() {
        if i + 1 < v.len() && v[i] < v[i + 1] {
            total -= v[i] as i64;
        } else {
            total += v[i] as i64;
        }
    }
    total as u32
}

fn main() {
    println!("{}", romain_vers_entier("MMXXIV"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversions() {
        assert_eq!(romain_vers_entier("III"), 3);
        assert_eq!(romain_vers_entier("IV"), 4);
        assert_eq!(romain_vers_entier("IX"), 9);
        assert_eq!(romain_vers_entier("LVIII"), 58);
        assert_eq!(romain_vers_entier("MCMXCIV"), 1994);
        assert_eq!(romain_vers_entier("MMXXIV"), 2024);
    }
}
