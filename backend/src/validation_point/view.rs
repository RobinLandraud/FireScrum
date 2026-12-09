use axum::{extract::State, http::StatusCode};
use sea_orm::DatabaseConnection;

use super::controller::{PointUpdate, ValidationPointPath};
use super::model;
use crate::error::AppError;
use crate::extract::{AppJson, AppPath};
use crate::task::{self, model::TaskStatus};
use crate::user_story;

/// 404 if the point does not exist, 409 if the US is finished or if a point of a "Terminé" task is unchecked.
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(ValidationPointPath { id }): AppPath<ValidationPointPath>,
    AppJson(body): AppJson<PointUpdate>,
) -> Result<StatusCode, AppError> {
    let point = model::get(&db, id).await?;
    let task = task::model::get(&db, point.task_id).await?;
    user_story::controller::ensure_editable(&db, task.user_story_id).await?;
    if !body.checked && task.status == TaskStatus::Done {
        return Err(AppError::Conflict("Sors d'abord la tâche de Terminé.".into()));
    }
    model::set_checked(&db, id, body.checked).await?;
    Ok(StatusCode::NO_CONTENT)
}
