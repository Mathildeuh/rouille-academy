# 🧮 Project: the calculator

You're going to build a calculator that understands expressions like `2 * (3 + 4) - 1`. It's a classic project that uses **enums**, **Result**, **recursion** and **iterators**.

The code is in `projets/calculatrice/src/lib.rs`: it's a real library crate. Each step's tests are in `projets/calculatrice/tests/`.

> 🗒️ The names in the code are French: `Token` = token, `Number` = number, `Plus` / `Minus` / `Times` / `Divide` = + / - / * / /, `LParen` / `RParen` = ( / ), `term` = term, `factor` = factor, `evaluate` = evaluate.

## Step 1: the tokenizer

Turn the text into a list of **tokens**:

```
"(3.5*2)-1"  →  [LParen, Number(3.5), Times, Number(2.0), RParen, Minus, Number(1.0)]
```

Method: go through the characters with `chars().peekable()`. `peek()` looks at the next character **without consuming it**: ideal for reading a number with several digits.

```rust
let mut chars = expr.chars().peekable();
while let Some(&c) = chars.peek() {
    match c {
        ' ' => { chars.next(); }
        '0'..='9' | '.' => { /* collect the digits */ }
        '+' => { tokens.push(Token::Plus); chars.next(); }
        // ...
        other => return Err(CalcError::UnknownChar(other)),
    }
}
```

## Step 2: recursive descent evaluation

The challenge: `2 + 3 * 4` is 14, not 20. Precedence turns into a **grammar**:

```
expression := term   (('+' | '-') term)*
term      := factor (('*' | '/') factor)*
factor    := Number | '-' factor | '(' expression ')'
```

Each line becomes a method of the `Parser`. For example:

```rust
fn expression(&mut self) -> Result<f64, CalcError> {
    let mut value = self.term()?;
    loop {
        match self.running() {
            Some(Token::Plus) => { self.advance(); value += self.term()?; }
            Some(Token::Minus) => { self.advance(); value -= self.term()?; }
            _ => return Ok(value),
        }
    }
}
```

`term` has exactly the same shape with `*` and `/`. `factor` reads a number, a unary minus (by calling itself) or a parenthesis (by calling `expression` again: that's where the recursion happens).

Finally, `evaluate` tokenizes, creates the parser, calls `expression()` and checks that **no** token is left.

## Step 3: clean errors

- division by zero → `DivisionByZero` (check the divisor in `term`),
- `(1 + 2` → `MissingParen`,
- `1 +`, `1 2`, `""` → `InvalidExpression`,
- and readable messages thanks to `impl Display`.

> 🏁 Bonus once you're done: add the power operator `^` (higher precedence than `*`), or variables (`x = 3`, then `x * 2`) with a `HashMap`.
