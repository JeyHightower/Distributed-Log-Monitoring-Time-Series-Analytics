use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum LogSeverity {
    Info,
    Warning,
    Critical,
    Debug,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LogEntry {
    pub id: String,
    pub timestamp: String,
    pub severity: LogSeverity,
    pub name: String,
    pub message: String,
}


