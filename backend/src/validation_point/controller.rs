use serde::{Deserialize, Serialize};
use ts_rs::TS;
use utoipa::IntoParams;

use super::model;

#[derive(Serialize, Deserialize, TS)]
#[ts(export)]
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

#[derive(Deserialize, TS)]
#[ts(export)]
pub struct PointUpdate {
    pub checked: bool,
}

/// Path parameters of the routes of one validation point: the `{id}` of the URL.
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct ValidationPointPath {
    /// Validation point id.
    pub id: i64,
}
