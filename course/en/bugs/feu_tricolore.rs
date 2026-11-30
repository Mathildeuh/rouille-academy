// Bug of the day: Traffic light
//
// `next` gives the next colour: red, then green, then amber, then red again.
// This code does not compile. Fix it without touching the tests.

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
