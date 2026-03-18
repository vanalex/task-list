mod db;
mod models;
mod service;

use crate::db::{connection::connect_db, repository::TaskRepository};
use crate::models::{CreateTaskRequest, Task, UpdateTaskRequest};
use crate::service::{ServiceError, TaskService};
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    routing::{get, post},
};
use serde::Serialize;
use std::net::SocketAddr;

#[derive(Clone)]
struct AppState {
    task_service: TaskService,
}

#[tokio::main]
async fn main() {
    let db = connect_db().await.expect("failed to connect to SurrealDB");
    let repository = TaskRepository::new(db);
    let task_service = TaskService::new(repository);
    let state = AppState { task_service };

    let app = Router::new()
        .route("/health", get(health))
        .route("/tasks", post(create_task).get(list_tasks))
        .route(
            "/tasks/{id}",
            get(get_task).put(update_task).delete(delete_task),
        )
        .with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    println!("listening on http://{addr}");

    axum::serve(listener, app).await.expect("server error");
}

async fn health() -> &'static str {
    "OK"
}

#[derive(Debug, Serialize)]
struct ErrorResponse {
    error: String,
}

type ApiError = (StatusCode, Json<ErrorResponse>);
type ApiResult<T> = Result<T, ApiError>;

async fn create_task(
    State(state): State<AppState>,
    Json(payload): Json<CreateTaskRequest>,
) -> ApiResult<(StatusCode, Json<Task>)> {
    let task = state
        .task_service
        .create_task(payload)
        .await
        .map_err(service_error_to_api_error)?;

    Ok((StatusCode::CREATED, Json(task)))
}

async fn list_tasks(State(state): State<AppState>) -> ApiResult<Json<Vec<Task>>> {
    let tasks = state
        .task_service
        .list_tasks()
        .await
        .map_err(service_error_to_api_error)?;
    Ok(Json(tasks))
}

async fn get_task(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Json<Task>> {
    let task = state
        .task_service
        .get_task(id)
        .await
        .map_err(service_error_to_api_error)?;
    Ok(Json(task))
}

async fn update_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTaskRequest>,
) -> ApiResult<Json<Task>> {
    let task = state
        .task_service
        .update_task(id, payload)
        .await
        .map_err(service_error_to_api_error)?;
    Ok(Json(task))
}

async fn delete_task(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    state
        .task_service
        .delete_task(id)
        .await
        .map_err(service_error_to_api_error)?;
    Ok(StatusCode::NO_CONTENT)
}

fn service_error_to_api_error(error: ServiceError) -> ApiError {
    match error {
        ServiceError::BadRequest(message) => (
            StatusCode::BAD_REQUEST,
            Json(ErrorResponse { error: message }),
        ),
        ServiceError::NotFound(message) => (
            StatusCode::NOT_FOUND,
            Json(ErrorResponse { error: message }),
        ),
        ServiceError::Internal(message) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorResponse { error: message }),
        ),
    }
}
