# 🧮 Project: the calculator

You're going to build a calculator that understands expressions like `2 * (3 + 4) - 1`. It's a classic project that uses **enums**, **Result**, **recursion** and **iterators**.

The code is in `projets/calculatrice/src/lib.rs`: it's a real library crate. Each step's tests are in `projets/calculatrice/tests/`.

> 🗒️ The names in the code are French: `Jeton` = token, `Nombre` = number, `Plus` / `Moins` / `Fois` / `Divise` = + / - / * / /, `ParenG` / `ParenD` = ( / ), `terme` = term, `facteur` = factor, `evaluer` = evaluate.

## Step 1: the tokenizer

Turn the text into a list of **tokens**:

```
"(3.5*2)-1"  →  [ParenG, Nombre(3.5), Fois, Nombre(2.0), ParenD, Moins, Nombre(1.0)]
```

Method: go through the characters with `chars().peekable()`. `peek()` looks at the next character **without consuming it**: ideal for reading a number with several digits.

```rust
let mut chars = expr.chars().peekable();
while let Some(&c) = chars.peek() {
    match c {
        ' ' => { chars.next(); }
        '0'..='9' | '.' => { /* collect the digits */ }
        '+' => { jetons.push(Jeton::Plus); chars.next(); }
        // ...
        autre => return Err(CalcErreur::CaractereInconnu(autre)),
    }
}
```

## Step 2: recursive descent evaluation

The challenge: `2 + 3 * 4` is 14, not 20. Precedence turns into a **grammar**:

```
expression := terme   (('+' | '-') terme)*
terme      := facteur (('*' | '/') facteur)*
facteur    := Nombre | '-' facteur | '(' expression ')'
```

Each line becomes a method of the `Parseur`. For example:

```rust
fn expression(&mut self) -> Result<f64, CalcErreur> {
    let mut valeur = self.terme()?;
    loop {
        match self.courant() {
            Some(Jeton::Plus) => { self.avancer(); valeur += self.terme()?; }
            Some(Jeton::Moins) => { self.avancer(); valeur -= self.terme()?; }
            _ => return Ok(valeur),
        }
    }
}
```

`terme` has exactly the same shape with `*` and `/`. `facteur` reads a number, a unary minus (by calling itself) or a parenthesis (by calling `expression` again: that's where the recursion happens).

Finally, `evaluer` tokenizes, creates the parser, calls `expression()` and checks that **no** token is left.

## Step 3: clean errors

- division by zero → `DivisionParZero` (check the divisor in `terme`),
- `(1 + 2` → `ParentheseManquante`,
- `1 +`, `1 2`, `""` → `ExpressionInvalide`,
- and readable messages thanks to `impl Display`.

> 🏁 Bonus once you're done: add the power operator `^` (higher precedence than `*`), or variables (`x = 3`, then `x * 2`) with a `HashMap`.
