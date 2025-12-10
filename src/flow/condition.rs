use crate::task::types::TaskResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlowCondition {
    Always,
    Success,
    Failure,
}

impl FlowCondition {
    pub fn is_triggered(&self, result: &TaskResult) -> bool {
        match self {
            FlowCondition::Always => true,
            FlowCondition::Success => result.is_ok(),
            FlowCondition::Failure => result.is_err(),
        }
    }
}
