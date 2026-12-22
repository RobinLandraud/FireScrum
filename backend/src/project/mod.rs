pub mod controller;
pub mod model;
mod view;

use utoipa_axum::routes;

use crate::api::ApiRouter;

/// Routes of the project.
pub fn routes() -> ApiRouter {
    ApiRouter::new().routes(routes!(view::get))
}
