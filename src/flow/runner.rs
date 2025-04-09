use crate::task::{Task, TaskResult};
use crate::flow::Flow;

pub fn execute_flow(flow: &Flow) -> Vec<TaskResult> {
    flow.tasks.iter().map(|task| task.run()).collect()
}
