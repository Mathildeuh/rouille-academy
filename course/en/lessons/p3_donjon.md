# ⚔️ Project: the dungeon

The engine of a small turn-based role-playing game: characters, fights and items. Everything is **deterministic** (no randomness) so the tests are reliable.

Code: `projets/donjon/src/lib.rs`, tests: `projets/donjon/tests/`.

> 🗒️ The names in the code are French: `Personnage` = character, `pv` = hit points, `defense`, `attaque` = attack, `subir` = take damage, `soigner` = heal, `combat` = fight, `Objet` = item, `inventaire` = inventory, `utiliser` = use.

## Step 1: the character

- `est_vivant` (is alive): there are hit points left;
- `subir(puissance)`: damage = power − defence, **at least 1**, and never more than the remaining hit points;
- `soigner(montant)`: without going over `pv_max`.

Unsigned integers (`u32`) can't be negative: `self.pv - damage` **panics** in debug mode if `damage` is larger than `self.pv`! Use the safe methods:

```rust
puissance.saturating_sub(self.defense)   // stops at 0 instead of panicking
x.max(1)                                 // at least 1
x.min(self.pv)                           // at most pv
```

## Step 2: the fight

`combat(&mut a, &mut b)` takes **two** mutable references to two different characters: that's allowed, since they're two separate values.

A `loop`: `a` hits `b`; if `b` is dead, `a` wins; otherwise `b` strikes back; if `a` is dead, `b` wins. Count the turns!

## Step 3: the inventory

`Objet` is an enum with data. `utiliser(index)`:

1. checks the index exists (otherwise `Err("objet introuvable".to_string())`);
2. removes the item with `self.inventaire.remove(index)`: you get its **ownership**;
3. applies its effect with a `match`.

> 🏁 Bonus: add monsters with a `Combattant` trait, experience and levels, or a dungeon with several rooms to cross. And why not a real terminal game?
