// 🦀 modules1 — Modules et visibilité (solution)

mod boulangerie {
    fn recette_secrete() -> &'static str {
        "beurre"
    }

    pub fn croissant() -> String {
        format!("croissant au {}", recette_secrete())
    }

    pub mod four {
        pub fn temperature() -> u32 {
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
