// 🦀 macros1 — macro_rules! et les fragments
//
// Une macro déclarative transforme du code en code, AVANT la compilation :
//     macro_rules! nom { ($x:expr) => { ... }; }
// Elle s'appelle avec un `!` : `nom!(...)`.
//
// Chaque argument capturé a un « fragment » qui dit ce qu'il peut être :
//   - `expr`  : une expression (4, 2 + 1, f(x)…)
//   - `ident` : un identifiant (un nom de variable ou de fonction)
//   - `ty`    : un type, `tt` : un jeton quelconque…
//
// La macro `carre!` capture un `ident`… mais on l'appelle avec des nombres !
// Choisis le bon fragment.

macro_rules! carre {
    ($x:ident) => {
        $x * $x
    };
}

fn main() {
    println!("{}", carre!(2 + 1));
}

#[cfg(test)]
mod tests {
    #[test]
    fn carres() {
        assert_eq!(carre!(4), 16);
        assert_eq!(carre!(2 + 1), 9);
        assert_eq!(carre!(1.5), 2.25);
    }
}
