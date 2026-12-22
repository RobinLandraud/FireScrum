use serde::Serialize;
use utoipa::ToSchema;

use super::model;

/// The project, as shown in the sidebar.
#[derive(Serialize, ToSchema)]
pub struct ProjectOut {
    pub id: i64,
    pub name: String,
}

impl From<model::Model> for ProjectOut {
    /// Keeps the columns shown to the front.
    fn from(p: model::Model) -> Self {
        Self { id: p.id, name: p.name }
    }
}
