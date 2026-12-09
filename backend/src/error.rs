use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection},
    http::StatusCode,
    response::IntoResponse,
};
use sea_orm::{DbErr, SqlErr};
use serde::Serialize;
use utoipa::ToSchema;

/// Body of every error response.
#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: String,
}

pub enum AppError {
    NotFound,
    BadRequest(String),
    Conflict(String),
    /// Input refused by axum before the handler (body or path parameter): its status code and message.
    Rejected(StatusCode, String),
    Database(DbErr),
}

impl From<JsonRejection> for AppError {
    /// Keeps axum's status code (400, 415 or 422) and its explanation.
    fn from(r: JsonRejection) -> Self {
        AppError::Rejected(r.status(), format!("Invalid request: {}", r.body_text()))
    }
}

impl From<PathRejection> for AppError {
    /// Keeps axum's status code (400 for a value that does not parse) and its explanation.
    fn from(r: PathRejection) -> Self {
        AppError::Rejected(r.status(), format!("Invalid request: {}", r.body_text()))
    }
}

impl From<DbErr> for AppError {
    fn from(e: DbErr) -> Self {
        match e.sql_err() {
            Some(SqlErr::ForeignKeyConstraintViolation(_)) => return AppError::NotFound,
            Some(SqlErr::UniqueConstraintViolation(_)) => {
                return AppError::Conflict("conflit avec une donnée existante".into());
            }
            _ => {}
        }
        match e {
            DbErr::RecordNotFound(_) | DbErr::RecordNotUpdated => AppError::NotFound,
            _ => AppError::Database(e),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message) = match self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "introuvable".to_string()),
            AppError::BadRequest(m) => (StatusCode::BAD_REQUEST, m),
            AppError::Conflict(m) => (StatusCode::CONFLICT, m),
            AppError::Rejected(status, m) => (status, m),
            AppError::Database(e) => {
                eprintln!("erreur base de données : {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "erreur interne".to_string())
            }
        };
        (status, Json(ErrorBody { error: message })).into_response()
    }
}
