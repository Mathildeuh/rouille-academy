// 🦀 modules1 — Modules et visibilité
//
// Un module (`mod nom { ... }`) regroupe du code. Par défaut, tout ce qui
// est dans un module est PRIVÉ : invisible de l'extérieur.
// Le mot-clé `pub` rend un élément public.
//
// Rends publics les éléments nécessaires pour que `main` et les tests
// compilent — mais garde `recette_secrete` privée !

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
