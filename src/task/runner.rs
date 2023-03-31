use super::types::{Task, TaskResult};

pub fn run_task<T: Task>(task: &T) -> TaskResult {
    println!("Running task: {}", task.name());
    task.execute()
}