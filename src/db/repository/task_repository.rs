use crate::models::{NewTask, TaskRecord};
use surrealdb::{Surreal, engine::remote::ws::Client, types::RecordId};

#[derive(Clone)]
pub struct TaskRepository {
    db: Surreal<Client>,
}

impl TaskRepository {
    pub fn new(db: Surreal<Client>) -> Self {
        Self { db }
    }

    pub async fn create_task(
        &self,
        new_task: NewTask,
    ) -> Result<Option<TaskRecord>, surrealdb::Error> {
        self.db.create("tasks").content(new_task).await
    }

    pub async fn list_tasks(&self) -> Result<Vec<TaskRecord>, surrealdb::Error> {
        self.db.select("tasks").await
    }

    pub async fn get_task(&self, id: RecordId) -> Result<Option<TaskRecord>, surrealdb::Error> {
        self.db.select(id).await
    }

    pub async fn update_task(
        &self,
        id: RecordId,
        updated_task: NewTask,
    ) -> Result<Option<TaskRecord>, surrealdb::Error> {
        self.db.update(id).content(updated_task).await
    }

    pub async fn delete_task(&self, id: RecordId) -> Result<Option<TaskRecord>, surrealdb::Error> {
        let key = id.key;
        let mut response = self
            .db
            .query("DELETE FROM type::record('tasks', $id_key) RETURN BEFORE;")
            .bind(("id_key", key))
            .await?;

        response.take(0)
    }
}
