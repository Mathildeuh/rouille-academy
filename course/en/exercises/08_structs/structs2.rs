// 🦀 structs2 — Methods with impl
//
// Methods are defined in an `impl TypeName { ... }` block.
//   - `&self`     : the method reads the object
//   - `&mut self` : the method modifies the object
//   - no self     : associated function (like a constructor), called
//                   with `Type::function()`
//
// Complete the impl block of `Rectangle`.

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    // TODO: fn square(side: u32) -> Rectangle     (associated function: a square)
    // TODO: fn area(&self) -> u32
    // TODO: fn can_hold(&self, other: &Rectangle) -> bool
    //       (true if `other` is strictly smaller in both dimensions)
    // TODO: fn grow(&mut self, factor: u32)  (multiplies both sides)
}

fn main() {
    let r = Rectangle { width: 3, height: 4 };
    println!("{:?} has an area of {}", r, r.area());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn area() {
        assert_eq!(Rectangle { width: 3, height: 4 }.area(), 12);
        assert_eq!(Rectangle::square(5).area(), 25);
    }

    #[test]
    fn hold() {
        let big = Rectangle { width: 10, height: 8 };
        assert!(big.can_hold(&Rectangle::square(5)));
        assert!(!big.can_hold(&Rectangle { width: 11, height: 1 }));
    }

    #[test]
    fn grow() {
        let mut r = Rectangle { width: 2, height: 3 };
        r.grow(3);
        assert_eq!((r.width, r.height), (6, 9));
    }
}
