use serde::{Deserialize, Serialize};
use surrealdb::types::{RecordId, SurrealValue, ToSql};

#[derive(Debug, Clone, Serialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
    pub due_date: Option<String>,
    pub estimate_minutes: u32,
    pub completed: bool,
}

#[derive(Debug, Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct TaskRecord {
    pub id: RecordId,
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<TaskPriority>,
    pub tags: Option<Vec<String>>,
    pub due_date: Option<String>,
    pub estimate_minutes: Option<u32>,
    pub completed: Option<bool>,
}

impl From<TaskRecord> for Task {
    fn from(record: TaskRecord) -> Self {
        Self {
            id: record.id.to_sql(),
            title: record.title.unwrap_or_default(),
            description: record.description.unwrap_or_default(),
            priority: record.priority.unwrap_or_default(),
            tags: record.tags.unwrap_or_default(),
            due_date: record.due_date,
            estimate_minutes: record.estimate_minutes.unwrap_or_default(),
            completed: record.completed.unwrap_or(false),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: String,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
    pub due_date: Option<String>,
    pub estimate_minutes: u32,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTaskRequest {
    pub title: String,
    pub description: String,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
    pub due_date: Option<String>,
    pub estimate_minutes: u32,
    pub completed: bool,
}

#[derive(Debug, Serialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
pub struct NewTask {
    pub title: String,
    pub description: String,
    pub priority: TaskPriority,
    pub tags: Vec<String>,
    pub due_date: Option<String>,
    pub estimate_minutes: u32,
    pub completed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, SurrealValue)]
#[surreal(crate = "surrealdb::types")]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

impl Default for TaskPriority {
    fn default() -> Self {
        Self::Medium
    }
}
