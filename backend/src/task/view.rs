use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use sea_orm::{DatabaseConnection, TransactionTrait};

use super::controller::{NewTask, StatusUpdate, TaskOut, TaskPath};
use super::model::{self, TaskStatus};
use crate::error::AppError;
use crate::extract::{AppJson, AppPath};
use crate::user_story::{self, controller::UserStoryPath};
use crate::validation_point;

pub async fn create(
    State(db): State<DatabaseConnection>,
    AppPath(UserStoryPath { id: user_story_id }): AppPath<UserStoryPath>,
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
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(TaskPath { id }): AppPath<TaskPath>,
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
pub async fn delete(State(db): State<DatabaseConnection>, AppPath(TaskPath { id }): AppPath<TaskPath>) -> Result<StatusCode, AppError> {
    let task = model::get(&db, id).await?;
    user_story::controller::ensure_editable(&db, task.user_story_id).await?;
    model::delete(&db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn update_status(
    State(db): State<DatabaseConnection>,
    AppPath(TaskPath { id }): AppPath<TaskPath>,
    AppJson(body): AppJson<StatusUpdate>,
) -> Result<StatusCode, AppError> {
    let task = model::get(&db, id).await?;
    user_story::controller::ensure_editable(&db, task.user_story_id).await?;
    body.validate(&db, id).await?;
    model::set_status(&db, id, body.status).await?;
    Ok(StatusCode::NO_CONTENT)
}
