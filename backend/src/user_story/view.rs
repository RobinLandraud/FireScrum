use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use sea_orm::{DatabaseConnection, TransactionTrait};

use super::controller::{self, FeatureUpdate, NewUserStory, UserStoryOut, UserStoryUpdate};
use super::model;
use crate::api::IdPath;
use crate::error::{AppError, ErrorBody};
use crate::extract::{AppJson, AppPath};
use crate::project::model::PROJECT_ID;
use crate::task;

/// All USs of the project (with their tasks), with or without a feature.
#[utoipa::path(
    get,
    path = "/api/user-stories",
    tag = "user-story",
    operation_id = "listUserStories",
    security(("session" = [])),
    responses((status = 200, description = "User stories of the project", body = Vec<UserStoryOut>))
)]
pub async fn list(State(db): State<DatabaseConnection>) -> Result<Json<Vec<UserStoryOut>>, AppError> {
    let stories = model::for_project(&db, PROJECT_ID).await?;
    Ok(Json(controller::serialize_many(&db, stories).await?))
}

/// Creates the US and its tasks in a single transaction. 404 if `feature_id` matches no feature.
#[utoipa::path(
    post,
    path = "/api/user-stories",
    tag = "user-story",
    operation_id = "createUserStory",
    security(("session" = [])),
    request_body = NewUserStory,
    responses(
        (status = 201, description = "User story created with its tasks", body = UserStoryOut),
        (status = 400, description = "Blank title, velocity outside Fibonacci, no task, or a task without a name", body = ErrorBody),
        (status = 404, description = "Feature missing", body = ErrorBody),
    )
)]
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
#[utoipa::path(
    put,
    path = "/api/user-stories/{id}",
    tag = "user-story",
    operation_id = "updateUserStory",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = UserStoryUpdate,
    responses(
        (status = 204, description = "User story updated"),
        (status = 400, description = "Blank title or velocity outside Fibonacci", body = ErrorBody),
        (status = 404, description = "User story or feature missing", body = ErrorBody),
        (status = 409, description = "User story finished", body = ErrorBody),
    )
)]
pub async fn update(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id }): AppPath<IdPath<i64>>,
    AppJson(body): AppJson<UserStoryUpdate>,
) -> Result<StatusCode, AppError> {
    body.validate()?;
    controller::ensure_editable(&db, id).await?;
    model::update(&db, id, body.feature_id, body.title.trim(), &body.description, body.velocity).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Accepts the US: it leaves the Sandbox and can enter a sprint. 404 if the US does not exist.
#[utoipa::path(
    post,
    path = "/api/user-stories/{id}/validate",
    tag = "user-story",
    operation_id = "validateUserStory",
    security(("session" = [])),
    params(IdPath<i64>),
    responses(
        (status = 204, description = "User story accepted"),
        (status = 404, description = "User story missing", body = ErrorBody),
    )
)]
pub async fn validate(State(db): State<DatabaseConnection>, AppPath(IdPath { id }): AppPath<IdPath<i64>>) -> Result<StatusCode, AppError> {
    model::validate(&db, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Moves the US to a feature, or out of its feature with `null`.
/// 404 if the US or the feature does not exist, 409 if the US is finished.
#[utoipa::path(
    patch,
    path = "/api/user-stories/{id}/feature",
    tag = "user-story",
    operation_id = "setUserStoryFeature",
    security(("session" = [])),
    params(IdPath<i64>),
    request_body = FeatureUpdate,
    responses(
        (status = 204, description = "Feature of the user story changed"),
        (status = 404, description = "User story or feature missing", body = ErrorBody),
        (status = 409, description = "User story finished", body = ErrorBody),
    )
)]
pub async fn set_feature(
    State(db): State<DatabaseConnection>,
    AppPath(IdPath { id }): AppPath<IdPath<i64>>,
    AppJson(body): AppJson<FeatureUpdate>,
) -> Result<StatusCode, AppError> {
    controller::ensure_editable(&db, id).await?;
    model::set_feature(&db, id, body.feature_id).await?;
    Ok(StatusCode::NO_CONTENT)
}
