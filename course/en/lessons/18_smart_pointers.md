# 🧠 Smart pointers

A smart pointer is a struct that behaves like a reference, but with **superpowers**: ownership, counting, checks…

## `Box<T>`: on the heap

```rust
let b = Box::new(5);   // 5 is stored on the heap
println!("{}", *b + 1); // * gives access to the value
```

Uses:

- **recursive types**: their size would be infinite without indirection;
- big data you want to move without copying;
- trait objects: `Box<dyn Trait>`.

```rust
enum List {
    Element(i32, Box<List>),
    Empty,
}
```

## `Rc<T>`: several owners

**R**eference **C**ounted: a counter of owners. The value is freed when the last one goes away.

```rust
use std::rc::Rc;

let shared = Rc::new(String::from("shared data"));
let a = Rc::clone(&shared);   // doesn't copy the string: counter +1
let b = Rc::clone(&shared);
println!("{}", Rc::strong_count(&shared)); // 3
```

`Rc` only gives **read** access, and it's limited to a single thread.

## `RefCell<T>`: interior mutability

The borrowing rules are checked at **runtime** instead of compile time:

```rust
use std::cell::RefCell;

let my_cell = RefCell::new(vec![1, 2]);
my_cell.borrow_mut().push(3);       // mutable borrow
println!("{:?}", my_cell.borrow()); // immutable borrow
```

If you break the golden rule (two `borrow_mut` at the same time), the program **panics** instead of not compiling.

## The `Rc<RefCell<T>>` pair

Several owners **and** modification: typical of graphs or of shared state in a user interface.

```rust
let account = Rc::new(RefCell::new(0));
let copy = Rc::clone(&account);
*copy.borrow_mut() += 1;
```

## Summary

| Type | Owners | Modification | Threads |
|---|---|---|---|
| `Box<T>` | 1 | if `mut` | ✅ |
| `Rc<T>` | several | ❌ | ❌ |
| `RefCell<T>` | 1 | ✅ (checked at runtime) | ❌ |
| `Arc<T>` | several | ❌ | ✅ |
| `Mutex<T>` | 1 | ✅ (lock) | ✅ |
