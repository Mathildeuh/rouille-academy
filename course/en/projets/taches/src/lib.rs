//! ✅ Mini-project: the task manager
//!
//! A real little to-do list library, in 3 steps:
//!
//!   1. add, complete, delete tasks (structs, Vec, Result)
//!   2. sort, filter, search (iterators, closures, Ord)
//!   3. save / reload from text (String, parse, errors)
//!
//! The tests are in `tests/`. Replace the `todo!()`s step by step.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Normal,
    High,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub done: bool,
}

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NotFound(u32),
    AlreadyDone(u32),
    InvalidLine(usize),
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::NotFound(id) => write!(f, "task {id} not found"),
            TaskError::AlreadyDone(id) => write!(f, "task {id} already done"),
            TaskError::InvalidLine(n) => write!(f, "invalid line {n}"),
        }
    }
}

#[derive(Debug, Default)]
pub struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskList {
    pub fn new() -> Self {
        TaskList { tasks: Vec::new(), next_id: 1 }
    }

    // ------------------------------------------------------------ step 1

    /// Adds a task (not done) and returns its id.
    /// Ids start at 1 and are never reused.
    pub fn add(&mut self, title: &str, priority: Priority) -> u32 {
        todo!("step 1")
    }

    /// Gets a task by its id.
    pub fn get(&self, id: u32) -> Option<&Task> {
        todo!("step 1")
    }

    /// Marks a task as done.
    /// Errors: NotFound if the id doesn't exist, AlreadyDone if it's already done.
    pub fn finish(&mut self, id: u32) -> Result<(), TaskError> {
        todo!("step 1")
    }

    /// Deletes a task and returns it.
    pub fn remove(&mut self, id: u32) -> Result<Task, TaskError> {
        todo!("step 1")
    }

    /// The tasks not done yet, in the order they were added.
    pub fn remaining(&self) -> Vec<&Task> {
        todo!("step 1")
    }

    // ------------------------------------------------------------ step 2

    /// All the tasks not done, from highest to lowest
    /// priority; at equal priority, by ascending id.
    pub fn by_priority(&self) -> Vec<&Task> {
        todo!("step 2")
    }

    /// The tasks whose title contains `word`, ignoring case.
    pub fn search(&self, word: &str) -> Vec<&Task> {
        todo!("step 2")
    }

    /// (number of tasks done, total number)
    pub fn stats(&self) -> (usize, usize) {
        todo!("step 2")
    }

    // ------------------------------------------------------------ step 3

    /// One line per task, in the format `id|done|priority|title`:
    ///     1|x|haute|Acheter du pain
    ///     2| |basse|Apprendre Rust
    /// (`x` if done, a space otherwise; priority in lowercase: basse, normale, haute.)
    pub fn to_text(&self) -> String {
        todo!("step 3")
    }

    /// The reverse of `to_text`. Empty lines are ignored.
    /// On a malformed line: Err(InvalidLine(line number, starting from 1)).
    /// The next id must be (largest id) + 1.
    pub fn from_text(text: &str) -> Result<TaskList, TaskError> {
        todo!("step 3")
    }
}
