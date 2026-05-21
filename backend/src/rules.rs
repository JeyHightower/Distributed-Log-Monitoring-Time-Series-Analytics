use crate::LogEntry;
use shared::LogSeverity;

pub struct AlertRule {
    pub id: String,
    pub field: String,
    pub target_value: LogSeverity,
}

impl AlertRule {
    //constructor
    pub fn new(id: String, field: String, target_value:LogSeverity) -> Self {
        Self {
            id,
            field,
            target_value,
        }
    }

    //Method (validate)
    pub fn validate(&self, log:&LogEntry){
        if log.severity == self.target_value{
            println!{"ALERT [Rule {}] fired for log: {}",self.id, log.message};
        }

    }
}