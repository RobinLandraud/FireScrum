//! Assembles every route and the OpenAPI document that describes them (see docs/specs/014).

mod access;
mod params;
mod router;

pub use params::IdPath;
pub use router::ApiRouter;

use axum::Router;
use sea_orm::DatabaseConnection;
use utoipa::openapi::security::{ApiKey, ApiKeyValue, SecurityScheme};
use utoipa::{Modify, OpenApi};

use crate::error::ErrorBody;
use crate::{feature, health, project, sprint, task, user_story, validation_point};

/// Parts shared by every route: the error body and the `session` security scheme.
#[derive(OpenApi)]
#[openapi(components(schemas(ErrorBody)), modifiers(&SessionScheme))]
struct ApiDoc;

/// Adds the `session` security scheme that signed-in routes refer to.
struct SessionScheme;

impl Modify for SessionScheme {
    /// Declares `session` as an API key carried by a cookie.
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        // Cookie name settled by #14, which also checks it.
        openapi
            .components
            .get_or_insert_with(Default::default)
            .add_security_scheme(access::SESSION, SecurityScheme::ApiKey(ApiKey::Cookie(ApiKeyValue::new("session"))));
    }
}

/// Builds the routes and their OpenAPI document together, so they cannot differ.
pub fn build() -> (Router<DatabaseConnection>, utoipa::openapi::OpenApi) {
    let (router, doc) = ApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::routes())
        .merge(project::routes())
        .split_for_parts();

    // Modules not migrated yet: plain axum routes, outside the contract until their task of plan 014.
    let router = router
        .merge(feature::routes())
        .merge(user_story::routes())
        .merge(task::routes())
        .merge(validation_point::routes())
        .merge(sprint::routes());
    (router, doc)
}

#[cfg(test)]
mod tests {
    /// `build()` does not panic, and the routes mounted through `ApiRouter` are in the document.
    #[test]
    fn every_contract_route_is_documented() {
        let (_, doc) = super::build();
        assert!(doc.paths.paths.contains_key("/api/health"));
        assert!(doc.paths.paths.contains_key("/api/project"));
    }

    /// Writes `contracts/openapi.json`, the source of the generated front client (run by `just contracts`,
    /// like every `cargo test`).
    #[test]
    fn export_openapi() {
        let (_, doc) = super::build();
        let json = doc.to_pretty_json().expect("the OpenAPI document serializes");
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../contracts/openapi.json");
        std::fs::write(file, json + "\n").expect("contracts/ is writable");
    }
}
