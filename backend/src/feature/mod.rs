pub mod controller;
pub mod model;
mod view;

use utoipa_axum::routes;

use crate::api::ApiRouter;

/// Routes of the features.
pub fn routes() -> ApiRouter {
    ApiRouter::new().routes(routes!(view::list, view::create)).routes(routes!(view::update))
}
