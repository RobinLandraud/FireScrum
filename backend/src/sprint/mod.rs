pub mod controller;
pub mod model;
mod view;

use utoipa_axum::routes;

use crate::api::ApiRouter;

/// Routes of the sprints.
pub fn routes() -> ApiRouter {
    ApiRouter::new()
        .routes(routes!(view::list, view::launch))
        .routes(routes!(view::current))
        .routes(routes!(view::get))
        .routes(routes!(view::close))
}
