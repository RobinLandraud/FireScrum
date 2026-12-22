use axum::{Json, extract::State, http::StatusCode};
use sea_orm::DatabaseConnection;

use super::controller::HealthOut;

/// Health of the API and of its database.
///
/// 503 when the database does not answer: the compose healthcheck (`wget --spider`) only reads the status code.
#[utoipa::path(
    get,
    path = "/api/health",
    tag = "health",
    operation_id = "getHealth",
    security(()),
    responses(
        (status = 200, description = "API and database up", body = HealthOut),
        (status = 503, description = "Database unreachable", body = HealthOut),
    )
)]
pub async fn check(State(db): State<DatabaseConnection>) -> (StatusCode, Json<HealthOut>) {
    let db_ok = db.ping().await.is_ok();
    let (code, status) = if db_ok {
        (StatusCode::OK, "ok")
    } else {
        (StatusCode::SERVICE_UNAVAILABLE, "unavailable")
    };
    (code, Json(HealthOut { status: status.into(), db: db_ok }))
}
