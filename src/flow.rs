use crate::task::{Task, TaskResult};

pub enum FlowExecutionMode {
    Sequential,
    Parallel,
}

pub struct Conditional {
    pub condition: Box<dyn Fn() -> bool + Send + Sync>,
}

pub struct TaskFlow {
    pub tasks: Vec<(Option<Conditional>, Task)>,
    pub mode: FlowExecutionMode,
}

impl TaskFlow {
    pub fn new(mode: FlowExecutionMode) -> Self {
        TaskFlow {
            tasks: Vec::new(),
            mode,
        }
    }

    pub fn add_task(&mut self, task: Task, conditional: Option<Conditional>) {
        self.tasks.push((conditional, task));
    }

    pub fn execute(&self) -> Vec<TaskResult> {
        match self.mode {
            FlowExecutionMode::Sequential => {
                let mut results = Vec::new();
                for (cond, task) in &self.tasks {
                    if cond.as_ref().map_or(true, |c| (c.condition)()) {
                        results.push(task.run());
                    }
                }
                results
            }
            FlowExecutionMode::Parallel => {
                use std::thread;
                let mut handles = Vec::new();
                for (cond, task) in &self.tasks {
                    let should_run = cond.as_ref().map_or(true, |c| (c.condition)());
                    if should_run {
                        let t = task.clone();
                        handles.push(thread::spawn(move || t.run()));
                    }
                }
                handles.into_iter().map(|h| h.join().unwrap()).collect()
            }
        }
    }
}
