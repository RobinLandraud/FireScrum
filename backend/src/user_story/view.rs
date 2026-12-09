use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use sea_orm::{DatabaseConnection, TransactionTrait};

use super::controller::{self, FeatureUpdate, NewUserStory, UserStoryOut, UserStoryPath, UserStoryUpdate};
use super::model;
use crate::error::AppError;
use crate::extract::{AppJson, AppPath};
use crate::project::model::PROJECT_ID;
use crate::task;

/// All USs of the project (with their tasks), with or without a feature.
pub async fn list(State(db): State<DatabaseConnection>) -> Result<Json<Vec<UserStoryOut>>, AppError> {
    let stories = model::for_project(&db, PROJECT_ID).await?;
    Ok(Json(controller::serialize_many(&db, stories).await?))
}

/// Creates the US and its tasks in a single transaction. 404 if `feature_id` matches no feature.
pub async fn create(
    State(db): State<DatabaseConnection>,
    AppJson(body): AppJson<NewUserStory>,
) -> Result<(StatusCode, Json<UserStoryOut>), AppError> {
    body.validate()?;
    let s = &body.story;
    let txn = db.begin().await?;
    let story = model::create(&txn, PROJECT_ID, s.feature_id, s.title.trim(), &s.description, s.velocity).await?;
    for t in &body.tasks {
        task::model::create_with_points(&txn, story.id, t.title.trim(), t.description.trim(), &t.validation_points)
            .await?;
    }
    txn.commit().await?;
    let mut out = controller::serialize_many(&db, vec![story]).await?;
    Ok((StatusCode::CREATED, Json(out.remove(0))))
}

/// 404 if the US or the feature does not exist, 409 if the US is finished.
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(UserStoryPath { id }): AppPath<UserStoryPath>,
    AppJson(body): AppJson<UserStoryUpdate>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    controller::ensure_editable(&db, id).await?;
    model::update(&db, id, body.feature_id, body.title.trim(), &body.description, body.velocity).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn validate(State(db): State<DatabaseConnection>, AppPath(UserStoryPath { id }): AppPath<UserStoryPath>) -> Result<StatusCode, AppError> {
    model::validate(&db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// 404 if the US or the feature does not exist, 409 if the US is finished.
pub async fn set_feature(
    State(db): State<DatabaseConnection>,
    AppPath(UserStoryPath { id }): AppPath<UserStoryPath>,
    AppJson(body): AppJson<FeatureUpdate>,
) -> Result<StatusCode, AppError> {
    controller::ensure_editable(&db, id).await?;
    model::set_feature(&db, id, body.feature_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
