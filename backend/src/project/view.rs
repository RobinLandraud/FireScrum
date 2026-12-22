use axum::{Json, extract::State};
use sea_orm::DatabaseConnection;

use super::controller::ProjectOut;
use super::model::{self, PROJECT_ID};
use crate::error::{AppError, ErrorBody};

/// The project (MVP: the single one, created by the initial migration).
#[utoipa::path(
    get,
    path = "/api/project",
    tag = "project",
    operation_id = "getProject",
    security(("session" = [])),
    responses(
        (status = 200, description = "The project", body = ProjectOut),
        (status = 404, description = "Project missing", body = ErrorBody),
    )
)]
pub async fn get(State(db): State<DatabaseConnection>) -> Result<Json<ProjectOut>, AppError> {
    Ok(Json(model::get(&db, PROJECT_ID).await?.into()))
}
