pub mod controller;
pub mod model;
mod view;

use utoipa_axum::routes;

use crate::api::ApiRouter;

/// Routes of the user stories.
pub fn routes() -> ApiRouter {
    ApiRouter::new()
        .routes(routes!(view::list, view::create))
        .routes(routes!(view::update))
        .routes(routes!(view::validate))
        .routes(routes!(view::set_feature))
}
