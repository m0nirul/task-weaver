pub trait Task {
    fn name(&self) -> &str;
    fn execute(&self) -> TaskResult;
}

pub type TaskResult = Result<(), String>;

pub struct SimpleTask {
    pub name: String,
    pub action: Box<dyn Fn() -> TaskResult + Send + Sync>,
}

impl Task for SimpleTask {
    fn name(&self) -> &str {
        &self.name
    }
    fn execute(&self) -> TaskResult {
        (self.action)()
    }
}