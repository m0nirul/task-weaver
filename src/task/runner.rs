use crate::task::types::{Task, TaskResult};

pub trait Runner {
    fn run(&self, task: &Task) -> TaskResult;
}

pub struct TaskRunner;

impl Runner for TaskRunner {
    fn run(&self, task: &Task) -> TaskResult {
        // Example logic remains, just moved into trait implementation
        match task {
            Task::Simple(ref name) => {
                Ok(format!("Task '{}' completed", name))
            }
            Task::Composite(ref tasks) => {
                for t in tasks {
                    self.run(t)?;
                }
                Ok("Composite task completed".to_string())
            }
        }
    }
}
