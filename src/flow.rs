use serde::Deserialize;
use rayon::prelude::*;
use anyhow::{Result, anyhow};
use crate::task::Task;
use std::process::Command;

#[derive(Debug, Deserialize)]
pub struct TaskFlow {
	pub tasks: Vec<Task>,
}

impl TaskFlow {
	/// Executes all tasks in the flow with respect to sequential/parallel execution and conditions
	pub fn execute(&self) -> Result<()> {
		let mut context = String::new();
		for task in &self.tasks {
			if !task.should_run(&context) {
				continue;
			}
			if task.parallel {
				let results: Vec<_> = self.tasks
					.par_iter()
					.filter(|t| t.parallel)
					.map(|t| Self::run_task(t))
					.collect();
				for result in results { result?; }
			} else {
				Self::run_task(task)?;
			}
		}
		Ok(())
	}
	
	fn run_task(task: &Task) -> Result<()> {
		let output = Command::new("sh")
			.arg("-c")
			.arg(&task.command)
			.output()?;
		if output.status.success() {
			Ok(())
		} else {
			Err(anyhow!("Task {} failed", task.name))
		}
	}
}
