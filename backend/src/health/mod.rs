mod controller;
mod view;

use utoipa_axum::routes;

use crate::api::ApiRouter;

/// Routes of the health check.
pub fn routes() -> ApiRouter {
    ApiRouter::new().routes(routes!(view::check))
}
