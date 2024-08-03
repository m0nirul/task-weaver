use crate::task::runner::TaskRunner;
use crate::task::types::{Task, TaskResult};

#[derive(Debug)]
pub enum ExecutionMode {
    Sequential,
    Parallel,
}

#[derive(Debug)]
pub struct Flow {
    pub tasks: Vec<Task>,
    pub mode: ExecutionMode,
}

impl Flow {
    pub fn new(tasks: Vec<Task>, mode: ExecutionMode) -> Self {
        Flow { tasks, mode }
    }

    pub fn execute(&self) -> Vec<TaskResult> {
        match self.mode {
            ExecutionMode::Sequential => self.execute_sequential(),
            ExecutionMode::Parallel => self.execute_parallel(),
        }
    }

    fn execute_sequential(&self) -> Vec<TaskResult> {
        let mut results = Vec::new();
        for task in &self.tasks {
            let result = TaskRunner::run(task);
            results.push(result);
            // If a task failed, stop execution
            if !result.success {
                break;
            }
        }
        results
    }

    fn execute_parallel(&self) -> Vec<TaskResult> {
        use std::thread;
        use std::sync::{Arc, Mutex};

        let results = Arc::new(Mutex::new(Vec::with_capacity(self.tasks.len())));
        let mut handles = vec![];

        for task in self.tasks.iter() {
            let task = task.clone();
            let results = Arc::clone(&results);
            let handle = thread::spawn(move || {
                let result = TaskRunner::run(&task);
                results.lock().unwrap().push(result);
            });
            handles.push(handle);
        }
        for handle in handles {
            let _ = handle.join();
        }
        let res = Arc::try_unwrap(results).unwrap().into_inner().unwrap();
        res
    }
}
