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
        self.tasks.push(Task {
            title: title.to_string(),
            status: Status::Pending,
        });
    }

    /// Mark the task at `index` done; false when there is none.
    pub fn complete(&mut self, index: usize) -> bool {
        match self.tasks.get_mut(index) {
            Some(task) => {
                task.status = Status::Done;
                true
            }
            None => false,
        }
    }

    /// How many tasks are still pending.
    pub fn pending(&self) -> usize {
        self.tasks
            .iter()
            .filter(|t| t.status == Status::Pending)
            .count()
    }
}
