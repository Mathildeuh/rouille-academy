# ⚔️ Project: the dungeon

The engine of a small turn-based role-playing game: characters, fights and items. Everything is **deterministic** (no randomness) so the tests are reliable.

Code: `projets/donjon/src/lib.rs`, tests: `projets/donjon/tests/`.

> 🗒️ The names in the code are French: `Character` = character, `hp` = hit points, `defense`, `attack` = attack, `take_hit` = take damage, `heal` = heal, `fight` = fight, `Object` = item, `inventory` = inventory, `use_it` = use.

## Step 1: the character

- `is_alive`: there are hit points left;
- `take_hit(power)`: damage = power − defence, **at least 1**, and never more than the remaining hit points;
- `heal(amount)`: without going over `max_hp`.

Unsigned integers (`u32`) can't be negative: `self.hp - damage` **panics** in debug mode if `damage` is larger than `self.hp`! Use the safe methods:

```rust
power.saturating_sub(self.defense)   // stops at 0 instead of panicking
x.max(1)                                 // at least 1
x.min(self.hp)                           // at most pv
```

## Step 2: the fight

`fight(&mut a, &mut b)` takes **two** mutable references to two different characters: that's allowed, since they're two separate values.

A `loop`: `a` hits `b`; if `b` is dead, `a` wins; otherwise `b` strikes back; if `a` is dead, `b` wins. Count the turns!

## Step 3: the inventory

`Object` is an enum with data. `use_it(index)`:

1. checks the index exists (otherwise `Err("item not found".to_string())`);
2. removes the item with `self.inventory.remove(index)`: you get its **ownership**;
3. applies its effect with a `match`.

> 🏁 Bonus: add monsters with a `Fighter` trait, experience and levels, or a dungeon with several rooms to cross. And why not a real terminal game?
