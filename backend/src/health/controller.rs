use serde::Serialize;
use utoipa::ToSchema;

/// State of the API and of its database.
#[derive(Serialize, ToSchema)]
pub struct HealthOut {
    /// "ok" or "unavailable".
    pub status: String,
    /// Whether the database answers.
    pub db: bool,
}
