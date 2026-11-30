# ✅ Project: the task manager

A complete to-do list library: adding, priorities, search, saving. It's the kind of code people write every day in real applications.

Code: `projets/taches/src/lib.rs`, tests: `projets/taches/tests/`.

> 🗒️ The names in the code are French: `Tache` = task, `ListeTaches` = task list, `ajouter` = add, `terminer` = complete, `supprimer` = delete, `Priorite` = priority (`Basse` / `Normale` / `Haute` = low / normal / high), `fait` = done.

## Step 1: the basic operations

The `ListeTaches` struct holds a `Vec<Tache>` and the next id to hand out.

- `ajouter` creates the task and **increments** `prochain_id` (ids are never reused, even after a deletion);
- `get`: `self.taches.iter().find(|t| t.id == id)`;
- `terminer` needs a **mutable** reference: `iter_mut().find(...)`, then `ok_or(TacheErreur::Introuvable(id))?` to turn the `Option` into a `Result`;
- `supprimer`: find the position with `position(...)`, then `self.taches.remove(pos)`.

## Step 2: sort and filter

`Priorite` derives `PartialOrd` and `Ord`: the order the variants are declared in (`Basse < Normale < Haute`) is used to compare.

```rust
v.sort_by(|a, b| b.priorite.cmp(&a.priorite).then(a.id.cmp(&b.id)));
```

`b.cmp(a)` gives **descending** order, and `.then(...)` breaks ties.

For a case-insensitive search: put the title and the word in lowercase with `to_lowercase()`.

## Step 3: save and reload

Text format with one line per task: `id|fait|priorite|titre`.

- `vers_texte` (to text): one `format!` per task, added to a `String`;
- `depuis_texte` (from text): `lines().enumerate()`, then `splitn(4, '|')`, which cuts into **at most 4 pieces**. So the title may contain `|`!
- every invalid piece produces `LigneInvalide(number)` (counting from 1).

> 💡 The `let ... else` syntax is perfect here:
> `let (Some(a), Some(b)) = (it.next(), it.next()) else { return Err(...) };`

> 🏁 Bonus: add a due date, or create a `src/main.rs` binary that uses your library to manage a real `taches.txt` file from the terminal (`std::env::args`, `std::fs`).
