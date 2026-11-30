// 🦀 modules1 — Modules and visibility
//
// A module (`mod name { ... }`) groups code. By default, everything
// inside a module is PRIVATE: invisible from outside.
// The `pub` keyword makes an item public.
//
// Make public the items needed for `main` and the tests
// to compile — but keep `recette_secrete` (secret recipe) private!

mod boulangerie {
    fn recette_secrete() -> &'static str {
        "beurre"
    }

    fn croissant() -> String {
        format!("croissant au {}", recette_secrete())
    }

    mod four {
        fn temperature() -> u32 {
            200
        }
    }
}

fn main() {
    println!("{}", boulangerie::croissant());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn croissant() {
        assert_eq!(boulangerie::croissant(), "croissant au beurre");
    }

    #[test]
    fn four() {
        assert_eq!(boulangerie::four::temperature(), 200);
    }
}
