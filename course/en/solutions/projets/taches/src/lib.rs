//! ✅ Mini-project: the task manager (solution)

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

    pub fn add(&mut self, title: &str, priority: Priority) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task { id, title: title.to_string(), priority, done: false });
        id
    }

    pub fn get(&self, id: u32) -> Option<&Task> {
        self.tasks.iter().find(|t| t.id == id)
    }

    pub fn finish(&mut self, id: u32) -> Result<(), TaskError> {
        let t = self.tasks.iter_mut().find(|t| t.id == id).ok_or(TaskError::NotFound(id))?;
        if t.done {
            return Err(TaskError::AlreadyDone(id));
        }
        t.done = true;
        Ok(())
    }

    pub fn remove(&mut self, id: u32) -> Result<Task, TaskError> {
        let pos = self.tasks.iter().position(|t| t.id == id).ok_or(TaskError::NotFound(id))?;
        Ok(self.tasks.remove(pos))
    }

    pub fn remaining(&self) -> Vec<&Task> {
        self.tasks.iter().filter(|t| !t.done).collect()
    }

    pub fn by_priority(&self) -> Vec<&Task> {
        let mut v = self.remaining();
        v.sort_by(|a, b| b.priority.cmp(&a.priority).then(a.id.cmp(&b.id)));
        v
    }

    pub fn search(&self, word: &str) -> Vec<&Task> {
        let word = word.to_lowercase();
        self.tasks.iter().filter(|t| t.title.to_lowercase().contains(&word)).collect()
    }

    pub fn stats(&self) -> (usize, usize) {
        (self.tasks.iter().filter(|t| t.done).count(), self.tasks.len())
    }

    pub fn to_text(&self) -> String {
        let mut s = String::new();
        for t in &self.tasks {
            let p = match t.priority {
                Priority::Low => "low",
                Priority::Normal => "normal",
                Priority::High => "high",
            };
            s.push_str(&format!("{}|{}|{}|{}\n", t.id, if t.done { "x" } else { " " }, p, t.title));
        }
        s
    }

    pub fn from_text(text: &str) -> Result<TaskList, TaskError> {
        let mut l = TaskList::new();
        for (i, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let err = TaskError::InvalidLine(i + 1);
            let mut parts = line.splitn(4, '|');
            let (Some(id), Some(done_flag), Some(prio), Some(title)) = (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                return Err(err);
            };
            let id: u32 = id.parse().map_err(|_| TaskError::InvalidLine(i + 1))?;
            let done = match done_flag {
                "x" => true,
                " " => false,
                _ => return Err(err),
            };
            let priority = match prio {
                "low" => Priority::Low,
                "normal" => Priority::Normal,
                "high" => Priority::High,
                _ => return Err(err),
            };
            l.tasks.push(Task { id, title: title.to_string(), priority, done });
            l.next_id = l.next_id.max(id + 1);
        }
        Ok(l)
    }
}
