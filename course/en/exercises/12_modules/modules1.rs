// 🦀 modules1 — Modules and visibility
//
// A module (`mod name { ... }`) groups code. By default, everything
// inside a module is PRIVATE: invisible from outside.
// The `pub` keyword makes an item public.
//
// Make public the items needed for `main` and the tests
// to compile — but keep `secret_recipe` private!

mod bakery {
    fn secret_recipe() -> &'static str {
        "butter"
    }

    fn croissant() -> String {
        format!("{} croissant", secret_recipe())
    }

    mod four {
        fn temperature() -> u32 {
            200
        }
    }
}

fn main() {
    println!("{}", bakery::croissant());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn croissant() {
        assert_eq!(bakery::croissant(), "butter croissant");
    }

    #[test]
    fn four() {
        assert_eq!(bakery::four::temperature(), 200);
    }
}
