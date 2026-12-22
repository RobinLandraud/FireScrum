use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use sea_orm::{DatabaseConnection, TransactionTrait};

use super::controller::{self, FeatureDetails, FeatureOut, NewFeature};
use super::model;
use crate::api::IdPath;
use crate::error::{AppError, ErrorBody};
use crate::extract::{AppJson, AppPath};
use crate::project::model::PROJECT_ID;
use crate::user_story;

/// Full backlog: features > USs > tasks > validation points.
#[utoipa::path(
    get,
    path = "/api/features",
    tag = "feature",
    operation_id = "listFeatures",
    security(("session" = [])),
    responses((status = 200, description = "Features of the project", body = Vec<FeatureOut>))
)]
pub async fn list(State(db): State<DatabaseConnection>) -> Result<Json<Vec<FeatureOut>>, AppError> {
    let features = model::for_project(&db, PROJECT_ID).await?;
    Ok(Json(controller::serialize_many(&db, features).await?))
}

/// Creates the feature and attaches the chosen USs to it, in a single transaction.
/// 400 if one of these USs does not exist or already has a feature.
#[utoipa::path(
    post,
    path = "/api/features",
    tag = "feature",
    operation_id = "createFeature",
    security(("session" = [])),
    request_body = NewFeature,
    responses(
        (status = 201, description = "Feature created", body = FeatureOut),
        (status = 400, description = "Blank title, or a US missing, already in a feature or finished", body = ErrorBody),
    )
)]
pub async fn create(
    State(db): State<DatabaseConnection>,
    AppJson(mut body): AppJson<NewFeature>,
) -> Result<(StatusCode, Json<FeatureOut>), AppError> {
    body.details.validate()?;
    body.user_story_ids.sort_unstable();
    body.user_story_ids.dedup();

    let txn = db.begin().await?;
    let feature = model::create(&txn, PROJECT_ID, body.details.title.trim(), &body.details.description).await?;
    let assigned = user_story::model::assign_unassigned(&txn, &body.user_story_ids, feature.id).await?;
    if assigned != body.user_story_ids.len() as u64 {
        return Err(AppError::BadRequest("les US doivent exister, ne pas avoir de feature et ne pas être terminées".into()));
    }
    txn.commit().await?;

    let mut out = controller::serialize_many(&db, vec![feature]).await?;
    Ok((StatusCode::CREATED, Json(out.remove(0))))
}

/// Edits the title and description. 404 if the feature does not exist.
#[utoipa::path(
    put,
    path = "/api/features/{id}",
    tag = "feature",
    operation_id = "updateFeature",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = FeatureDetails,
    responses(
        (status = 204, description = "Feature updated"),
        (status = 400, description = "Blank title", body = ErrorBody),
        (status = 404, description = "Feature missing", body = ErrorBody),
    )
)]
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id }): AppPath<IdPath<i64>>,
    AppJson(body): AppJson<FeatureDetails>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    model::update(&db, id, body.title.trim(), &body.description).await?;
    Ok(StatusCode::NO_CONTENT)
}
