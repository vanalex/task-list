use crate::{
    db::repository::TaskRepository,
    models::{CreateTaskRequest, NewTask, Task, UpdateTaskRequest},
};
use surrealdb::types::RecordId;

#[derive(Debug)]
pub enum ServiceError {
    BadRequest(String),
    NotFound(String),
    Internal(String),
}

#[derive(Clone)]
pub struct TaskService {
    repository: TaskRepository,
}

impl TaskService {
    pub fn new(repository: TaskRepository) -> Self {
        Self { repository }
    }

    pub async fn create_task(&self, payload: CreateTaskRequest) -> Result<Task, ServiceError> {
        validate_title(&payload.title)?;

        let new_task = NewTask {
            title: payload.title,
            description: payload.description,
            priority: payload.priority,
            tags: payload.tags,
            due_date: payload.due_date,
            estimate_minutes: payload.estimate_minutes,
            completed: false,
        };

        let created = self
            .repository
            .create_task(new_task)
            .await
            .map_err(map_db_error("create task"))?;

        let task =
            created.ok_or_else(|| ServiceError::Internal("task was not created".to_string()))?;
        Ok(task.into())
    }

    pub async fn list_tasks(&self) -> Result<Vec<Task>, ServiceError> {
        let mut tasks = self
            .repository
            .list_tasks()
            .await
            .map_err(map_db_error("list tasks"))?;
        tasks.sort_by(|left, right| left.id.cmp(&right.id));

        Ok(tasks.into_iter().map(Task::from).collect())
    }

    pub async fn get_task(&self, id: String) -> Result<Task, ServiceError> {
        let record_id = parse_task_record_id(&id)?;
        let task = self
            .repository
            .get_task(record_id)
            .await
            .map_err(map_db_error("get task"))?
            .ok_or_else(|| ServiceError::NotFound(format!("task not found: {id}")))?;

        Ok(task.into())
    }

    pub async fn update_task(
        &self,
        id: String,
        payload: UpdateTaskRequest,
    ) -> Result<Task, ServiceError> {
        validate_title(&payload.title)?;
        let record_id = parse_task_record_id(&id)?;

        let updated_task = NewTask {
            title: payload.title,
            description: payload.description,
            priority: payload.priority,
            tags: payload.tags,
            due_date: payload.due_date,
            estimate_minutes: payload.estimate_minutes,
            completed: payload.completed,
        };

        let task = self
            .repository
            .update_task(record_id, updated_task)
            .await
            .map_err(map_db_error("update task"))?
            .ok_or_else(|| ServiceError::NotFound(format!("task not found: {id}")))?;

        Ok(task.into())
    }

    pub async fn delete_task(&self, id: String) -> Result<(), ServiceError> {
        let record_id = parse_task_record_id(&id)?;
        self.repository
            .delete_task(record_id)
            .await
            .map_err(map_db_error("delete task"))?
            .ok_or_else(|| ServiceError::NotFound(format!("task not found: {id}")))?;

        Ok(())
    }
}

fn map_db_error(operation: &'static str) -> impl FnOnce(surrealdb::Error) -> ServiceError {
    move |error| {
        eprintln!("surrealdb error during {operation}: {error}");
        ServiceError::Internal(format!("database error while trying to {operation}"))
    }
}

fn validate_title(title: &str) -> Result<(), ServiceError> {
    if title.trim().is_empty() {
        return Err(ServiceError::BadRequest(
            "title must not be empty".to_string(),
        ));
    }
    Ok(())
}

fn parse_task_record_id(id: &str) -> Result<RecordId, ServiceError> {
    let trimmed = id.trim();
    if trimmed.is_empty() {
        return Err(ServiceError::BadRequest(
            "task id must not be empty".to_string(),
        ));
    }

    if let Some((table, key)) = trimmed.split_once(':') {
        if table != "tasks" {
            return Err(ServiceError::BadRequest(
                "task id must reference the tasks table".to_string(),
            ));
        }
        if key.is_empty() {
            return Err(ServiceError::BadRequest(
                "invalid task id format".to_string(),
            ));
        }
        return Ok(RecordId::new("tasks", key));
    }

    Ok(RecordId::new("tasks", trimmed))
}
