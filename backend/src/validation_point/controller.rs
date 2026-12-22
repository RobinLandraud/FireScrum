use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use super::model;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct ValidationPointOut {
    pub id: i64,
    pub label: String,
    pub checked: bool,
}

impl From<model::Model> for ValidationPointOut {
    fn from(p: model::Model) -> Self {
        Self { id: p.id, label: p.label, checked: p.checked }
    }
}

#[derive(Deserialize, ToSchema)]
pub struct PointUpdate {
    pub checked: bool,
}
