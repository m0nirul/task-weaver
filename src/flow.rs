pub mod runner;

use crate::task::{Task, TaskResult};

pub struct Flow {
    pub tasks: Vec<Task>,
}

impl Flow {
    pub fn new(tasks: Vec<Task>) -> Self {
        Flow { tasks }
    }

    pub fn execute(&self) -> Vec<TaskResult> {
        runner::execute_flow(self)
    }
}
