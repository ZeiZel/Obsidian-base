use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::JsonRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Serialize;

use crate::tasks::application::service::{TaskError, TaskService};

use super::dto::{ChangeStatus, CreateTask, ListTasks, TaskDto};

pub fn routes() -> Router<TaskService> {
    Router::new()
        .route("/", get(list).post(create))
        .route("/{id}", get(find).patch(change_status).delete(remove))
}

async fn create(
    State(service): State<TaskService>,
    body: Result<Json<CreateTask>, JsonRejection>,
) -> Result<(StatusCode, Json<TaskDto>), ApiError> {
    let Json(input) = body?;
    let task = service.create(&input.title).await?;
    Ok((StatusCode::CREATED, Json(task.into())))
}

async fn list(
    State(service): State<TaskService>,
    Query(params): Query<ListTasks>,
) -> Result<Json<Vec<TaskDto>>, ApiError> {
    let tasks = service
        .list(params.done, params.limit, params.offset)
        .await?;
    Ok(Json(tasks.into_iter().map(TaskDto::from).collect()))
}

async fn find(
    State(service): State<TaskService>,
    Path(id): Path<i32>,
) -> Result<Json<TaskDto>, ApiError> {
    Ok(Json(service.find(id).await?.into()))
}

async fn change_status(
    State(service): State<TaskService>,
    Path(id): Path<i32>,
    body: Result<Json<ChangeStatus>, JsonRejection>,
) -> Result<Json<TaskDto>, ApiError> {
    let Json(input) = body?;
    Ok(Json(service.change_status(id, input.done).await?.into()))
}

async fn remove(
    State(service): State<TaskService>,
    Path(id): Path<i32>,
) -> Result<StatusCode, ApiError> {
    service.remove(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(thiserror::Error, Debug)]
enum ApiError {
    #[error(transparent)]
    Task(#[from] TaskError),
    #[error(transparent)]
    Json(#[from] JsonRejection),
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, error) = match self {
            Self::Task(TaskError::InvalidTitle(error)) => {
                (StatusCode::BAD_REQUEST, error.to_string())
            }
            Self::Task(TaskError::NotFound) => (StatusCode::NOT_FOUND, "task not found".into()),
            Self::Json(error) => (error.status(), "invalid JSON request".into()),
            Self::Task(TaskError::Storage(error)) => {
                tracing::error!(?error, "database request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".into(),
                )
            }
        };
        (status, Json(ErrorBody { error })).into_response()
    }
}
