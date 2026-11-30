// Bug of the day: Traffic light (solution)

#[derive(Debug, PartialEq)]
enum Light {
    Red,
    Amber,
    Green,
}

fn next(f: Light) -> Light {
    match f {
        Light::Red => Light::Green,
        Light::Green => Light::Amber,
        Light::Amber => Light::Red,
    }
}

fn main() {
    println!("{:?}", next(Light::Red));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cases() {
        assert_eq!(next(Light::Red), Light::Green);
        assert_eq!(next(Light::Green), Light::Amber);
        assert_eq!(next(Light::Amber), Light::Red);
    }
}
