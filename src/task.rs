use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Task {
	pub name: String,
	pub command: String,
	pub on_success: Option<String>,
	pub run_if: Option<String>,
	#[serde(default)]
	pub parallel: bool,
}

impl Task {
	pub fn should_run(&self, context: &str) -> bool {
		if let Some(ref cond) = self.run_if {
			context.contains(cond)
		} else {
			true
		}
	}
}
