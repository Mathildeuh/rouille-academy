# ✅ Project: the task manager

A complete to-do list library: adding, priorities, search, saving. It's the kind of code people write every day in real applications.

Code: `projets/tasks/src/lib.rs`, tests: `projets/tasks/tests/`.

> 🗒️ The names in the code are French: `Task` = task, `TaskList` = task list, `add` = add, `finish` = complete, `remove` = delete, `Priority` = priority (`Low` / `Normal` / `High` = low / normal / high), `done_flag` = done.

## Step 1: the basic operations

The `TaskList` struct holds a `Vec<Task>` and the next id to hand out.

- `add` creates the task and **increments** `next_id` (ids are never reused, even after a deletion);
- `get`: `self.tasks.iter().find(|t| t.id == id)`;
- `finish` needs a **mutable** reference: `iter_mut().find(...)`, then `ok_or(TaskError::NotFound(id))?` to turn the `Option` into a `Result`;
- `remove`: find the position with `position(...)`, then `self.tasks.remove(pos)`.

## Step 2: sort and filter

`Priority` derives `PartialOrd` and `Ord`: the order the variants are declared in (`Low < Normal < High`) is used to compare.

```rust
v.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));
```

`b.cmp(a)` gives **descending** order, and `.then(...)` breaks ties.

For a case-insensitive search: put the title and the word in lowercase with `to_lowercase()`.

## Step 3: save and reload

Text format with one line per task: `id|done_flag|priority|title`.

- `to_text`: one `format!` per task, added to a `String`;
- `from_text`: `lines().enumerate()`, then `splitn(4, '|')`, which cuts into **at most 4 pieces**. So the title may contain `|`!
- every invalid piece produces `InvalidLine(number)` (counting from 1).

> 💡 The `let ... else` syntax is perfect here:
> `let (Some(a), Some(b)) = (it.next(), it.next()) else { return Err(...) };`

> 🏁 Bonus: add a due date, or create a `src/main.rs` binary that uses your library to manage a real `tasks.txt` file from the terminal (`std::env::args`, `std::fs`).
