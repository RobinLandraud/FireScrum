use sea_orm::DatabaseConnection;
use utoipa::openapi::OpenApi;
use utoipa_axum::router::{OpenApiRouter, UtoipaMethodRouter};

use super::access::Access;

/// The only way to mount a route: reads the access declared in its annotation and attaches its middleware.
#[derive(Default)]
pub struct ApiRouter(OpenApiRouter<DatabaseConnection>);

impl ApiRouter {
    /// Empty router, for a module to mount its handlers on.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts from a document holding the shared components.
    pub(super) fn with_openapi(doc: OpenApi) -> Self {
        Self(OpenApiRouter::with_openapi(doc))
    }

    /// Mounts the handlers of one `routes!(…)`, one handler per call.
    /// Panics at startup when the annotation declares no access, or one not supported yet.
    pub fn routes(self, route: UtoipaMethodRouter<DatabaseConnection>) -> Self {
        let access = Access::try_from(&route.1).unwrap_or_else(|e| panic!("{e}"));
        let route = match access {
            Access::Public => route,
            // #14 attaches the session check here.
            Access::SignedIn => route,
        };
        Self(self.0.routes(route))
    }

    /// Adds the routes of another module, with their OpenAPI description.
    pub fn merge(self, other: ApiRouter) -> Self {
        Self(self.0.merge(other.0))
    }

    /// Splits into the axum router to serve and the OpenAPI document of its routes.
    pub(super) fn split_for_parts(self) -> (axum::Router<DatabaseConnection>, OpenApi) {
        self.0.split_for_parts()
    }
}

#[cfg(test)]
mod tests {
    use utoipa_axum::routes;

    use super::ApiRouter;

    /// Route without `security(...)`.
    #[utoipa::path(get, path = "/missing", responses((status = 200, description = "ok")))]
    async fn missing() {}

    /// Mounting a route that declares no access stops the startup, naming the route.
    #[test]
    #[should_panic(expected = "GET /missing: no security declared")]
    fn mounting_a_route_without_access_panics() {
        let _ = ApiRouter::new().routes(routes!(missing));
    }
}
