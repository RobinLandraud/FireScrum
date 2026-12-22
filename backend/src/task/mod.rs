pub mod controller;
pub mod model;
mod view;

use utoipa_axum::routes;

use crate::api::ApiRouter;

/// Routes of the tasks.
pub fn routes() -> ApiRouter {
    ApiRouter::new()
        .routes(routes!(view::create))
        .routes(routes!(view::update, view::delete))
        .routes(routes!(view::update_status))
}
