#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Pending,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub status: Status,
}

#[derive(Debug, Default)]
pub struct TodoList {
    pub tasks: Vec<Task>,
}

impl TodoList {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a pending task.
    pub fn add(&mut self, title: &str) {
        // TODO: push a new Task with Status::Pending
    }

    /// Mark the task at `index` done; false when there is none.
    pub fn complete(&mut self, index: usize) -> bool {
        // TODO: use get_mut(index) and a match
        false
    }

    /// How many tasks are still pending.
    pub fn pending(&self) -> usize {
        // TODO: iterate, filter by status, count
        0
    }
}
