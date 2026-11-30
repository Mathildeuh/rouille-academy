// 🦀 variables1 — Déclarer une variable
//
// Le compilateur ne connaît pas `x` : il n'a jamais été déclaré.
// En Rust, on crée une variable avec le mot-clé `let`.
//
// ✅ Réussi quand le code compile et que les tests passent.
//    VS Code : sauvegarde (Ctrl+S). Terminal : `cargo rouille watch`.

fn la_reponse() -> i32 {
    x = 40;
    x + 2
}

fn main() {
    println!("La réponse est {}", la_reponse());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renvoie_42() {
        assert_eq!(la_reponse(), 42);
    }
}
