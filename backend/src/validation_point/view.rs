use axum::{extract::State, http::StatusCode};
use sea_orm::DatabaseConnection;

use super::controller::PointUpdate;
use super::model;
use crate::api::IdPath;
use crate::error::{AppError, ErrorBody};
use crate::extract::{AppJson, AppPath};
use crate::task::{self, model::TaskStatus};
use crate::user_story;

/// Checks or unchecks the point.
/// 404 if the point does not exist, 409 if the US is finished or if a point of a "Terminé" task is unchecked.
#[utoipa::path(
    patch,
    path = "/api/validation-points/{id}",
    tag = "validation-point",
    operation_id = "updateValidationPoint",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = PointUpdate,
    responses(
        (status = 204, description = "Point updated"),
        (status = 404, description = "Validation point missing", body = ErrorBody),
        (status = 409, description = "User story finished, or point of a done task unchecked", body = ErrorBody),
    )
)]
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id }): AppPath<IdPath<i64>>,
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
