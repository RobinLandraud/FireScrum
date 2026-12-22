use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use sea_orm::{DatabaseConnection, TransactionTrait};

use super::controller::{NewTask, StatusUpdate, TaskOut};
use super::model::{self, TaskStatus};
use crate::api::IdPath;
use crate::error::{AppError, ErrorBody};
use crate::extract::{AppJson, AppPath};
use crate::{user_story, validation_point};

/// Adds a task, with its validation points, to the US. 404 if the US does not exist, 409 if it is finished.
#[utoipa::path(
    post,
    path = "/api/user-stories/{id}/tasks",
    tag = "task",
    operation_id = "createTask",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = NewTask,
    responses(
        (status = 201, description = "Task created", body = TaskOut),
        (status = 400, description = "Blank name", body = ErrorBody),
        (status = 404, description = "User story missing", body = ErrorBody),
        (status = 409, description = "User story finished", body = ErrorBody),
    )
)]
pub async fn create(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id: user_story_id }): AppPath<IdPath<i64>>,
    AppJson(body): AppJson<NewTask>,
) -> Result<(StatusCode, Json<TaskOut>), AppError> {
    body.validate()?;
    user_story::controller::ensure_editable(&db, user_story_id).await?;
    let txn = db.begin().await?;
    let (task, points) = model::create_with_points(
        &txn,
        user_story_id,
        body.title.trim(),
        body.description.trim(),
        &body.validation_points,
    )
    .await?;
    txn.commit().await?;
    Ok((StatusCode::CREATED, Json(TaskOut::new(task, points.into_iter().map(Into::into).collect()))))
}

/// Same body as creation. Points are synced by label: a kept point keeps its checked
/// state, a removed point is deleted, a new label creates an unchecked point.
/// 404 if the task does not exist, 409 if a point is added to a done task or if its US is finished.
#[utoipa::path(
    put,
    path = "/api/tasks/{id}",
    tag = "task",
    operation_id = "updateTask",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = NewTask,
    responses(
        (status = 204, description = "Task updated"),
        (status = 400, description = "Blank name", body = ErrorBody),
        (status = 404, description = "Task missing", body = ErrorBody),
        (status = 409, description = "Point added to a done task, or user story finished", body = ErrorBody),
    )
)]
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id }): AppPath<IdPath<i64>>,
    AppJson(body): AppJson<NewTask>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    let txn = db.begin().await?;
    let task = model::get(&txn, id).await?;
    user_story::controller::ensure_editable(&txn, task.user_story_id).await?;
    let existing = validation_point::model::for_tasks(&txn, &[id]).await?;

    let removed: Vec<i64> =
        existing.iter().filter(|p| !body.validation_points.contains(&p.label)).map(|p| p.id).collect();
    let mut added: Vec<&String> =
        body.validation_points.iter().filter(|l| !existing.iter().any(|p| &p.label == *l)).collect();
    added.dedup();
    if task.status == TaskStatus::Done && !added.is_empty() {
        return Err(AppError::Conflict("une tâche terminée ne peut pas recevoir de nouveau point de validation".into()));
    }

    model::update(&txn, id, body.title.trim(), body.description.trim()).await?;
    validation_point::model::delete_many(&txn, &removed).await?;
    for label in added {
        validation_point::model::create(&txn, id, label).await?;
    }
    txn.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 404 if the task does not exist, 409 if its US is finished.
#[utoipa::path(
    delete,
    path = "/api/tasks/{id}",
    tag = "task",
    operation_id = "deleteTask",
    security(("session" = [])),
    params(IdPath<i64>),
    responses(
        (status = 204, description = "Task deleted"),
        (status = 404, description = "Task missing", body = ErrorBody),
        (status = 409, description = "User story finished", body = ErrorBody),
    )
)]
pub async fn delete(State(db): State<DatabaseConnection>, AppPath(IdPath { id }): AppPath<IdPath<i64>>) -> Result<StatusCode, AppError> {
    let task = model::get(&db, id).await?;
    user_story::controller::ensure_editable(&db, task.user_story_id).await?;
    model::delete(&db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Moves the task to another column of the board.
/// 404 if the task does not exist, 409 if its US is finished or if it goes to `done` with an unchecked point.
#[utoipa::path(
    patch,
    path = "/api/tasks/{id}/status",
    tag = "task",
    operation_id = "setTaskStatus",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = StatusUpdate,
    responses(
        (status = 204, description = "Status changed"),
        (status = 404, description = "Task missing", body = ErrorBody),
        (status = 409, description = "User story finished, or a validation point unchecked", body = ErrorBody),
    )
)]
pub async fn update_status(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id }): AppPath<IdPath<i64>>,
    AppJson(body): AppJson<StatusUpdate>,
) -> Result<StatusCode, AppError> {
    let task = model::get(&db, id).await?;
    user_story::controller::ensure_editable(&db, task.user_story_id).await?;
    body.validate(&db, id).await?;
    model::set_status(&db, id, body.status).await?;
    Ok(StatusCode::NO_CONTENT)
}
