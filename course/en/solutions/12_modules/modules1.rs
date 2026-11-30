// 🦀 modules1 — Modules and visibility (solution)

mod bakery {
    fn secret_recipe() -> &'static str {
        "butter"
    }

    pub fn croissant() -> String {
        format!("{} croissant", secret_recipe())
    }

    pub mod four {
        pub fn temperature() -> u32 {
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
