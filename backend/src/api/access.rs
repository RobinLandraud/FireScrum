//! Access of a route, read from the `security` of its `#[utoipa::path]` annotation.

use std::collections::BTreeMap;

use utoipa::openapi::path::{Operation, Paths};

/// Security scheme of a signed-in route: `security(("session" = []))`.
pub const SESSION: &str = "session";

/// Who may call a route.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// `security(())`
    Public,
    /// `security(("session" = []))`
    SignedIn,
}

impl TryFrom<&Paths> for Access {
    type Error = String;

    /// Access of the handlers of one `routes!(…)`: they must all declare the same one.
    fn try_from(paths: &Paths) -> Result<Self, String> {
        let mut found: Option<(String, Access)> = None;
        for (route, operation) in operations(paths) {
            let access = Access::of(&route, operation)?;
            match &found {
                None => found = Some((route, access)),
                Some((first, a)) if *a != access => {
                    return Err(format!("{first} and {route}: handlers mounted together must declare the same access"));
                }
                Some(_) => {}
            }
        }
        found.map(|(_, access)| access).ok_or_else(|| "routes!(…) without any operation".to_string())
    }
}

impl Access {
    /// `route` names the operation in the error, e.g. "GET /api/sprints".
    fn of(route: &str, operation: &Operation) -> Result<Self, String> {
        let requirements = operation.security.as_deref().ok_or_else(|| {
            format!(r#"{route}: no security declared, add security(("session" = [])) or security(())"#)
        })?;
        let [requirement] = requirements else {
            return Err(format!("{route}: exactly one security requirement expected"));
        };
        // The requirement only exposes its content through serde: {} or {"session": [scopes…]}.
        let schemes: BTreeMap<String, Vec<String>> = serde_json::to_value(requirement)
            .and_then(serde_json::from_value)
            .map_err(|e| format!("{route}: unreadable security requirement: {e}"))?;
        let mut schemes = schemes.into_iter();
        match (schemes.next(), schemes.next()) {
            (None, _) => Ok(Access::Public),
            (Some((scheme, scopes)), None) if scheme == SESSION => {
                if scopes.is_empty() {
                    Ok(Access::SignedIn)
                } else {
                    Err(format!("{route}: permissions are not supported yet (#23)"))
                }
            }
            (Some((scheme, _)), None) => Err(format!("{route}: unknown security scheme \"{scheme}\"")),
            (Some(_), Some(_)) => Err(format!("{route}: several security schemes in one requirement")),
        }
    }
}

/// Every operation of `paths`, named "METHOD /url".
fn operations(paths: &Paths) -> impl Iterator<Item = (String, &Operation)> {
    paths.paths.iter().flat_map(|(path, item)| {
        [
            ("GET", &item.get),
            ("PUT", &item.put),
            ("POST", &item.post),
            ("DELETE", &item.delete),
            ("OPTIONS", &item.options),
            ("HEAD", &item.head),
            ("PATCH", &item.patch),
            ("TRACE", &item.trace),
            ("QUERY", &item.query),
        ]
        .into_iter()
        .filter_map(move |(method, operation)| operation.as_ref().map(|op| (format!("{method} {path}"), op)))
    })
}

#[cfg(test)]
mod tests {
    use utoipa_axum::{router::UtoipaMethodRouter, routes};

    use super::Access;

    /// Public route.
    #[utoipa::path(get, path = "/public", security(()), responses((status = 200, description = "ok")))]
    async fn public() {}

    /// Signed-in route on the same URL as `public`.
    #[utoipa::path(post, path = "/public", security(("session" = [])), responses((status = 200, description = "ok")))]
    async fn signed_in_post_on_public_url() {}

    /// Signed-in route.
    #[utoipa::path(get, path = "/signed-in", security(("session" = [])), responses((status = 200, description = "ok")))]
    async fn signed_in() {}

    /// Route without `security(...)`.
    #[utoipa::path(get, path = "/missing", responses((status = 200, description = "ok")))]
    async fn missing() {}

    /// Route that is both public and signed in.
    #[utoipa::path(get, path = "/mixed", security((), ("session" = [])), responses((status = 200, description = "ok")))]
    async fn mixed() {}

    /// Route with a scheme that FireScrum does not define.
    #[utoipa::path(get, path = "/unknown", security(("api_key" = [])), responses((status = 200, description = "ok")))]
    async fn unknown() {}

    /// Route that requires a permission (supported from #23).
    #[utoipa::path(get, path = "/permission", security(("session" = ["sprint:close"])), responses((status = 200, description = "ok")))]
    async fn permission() {}

    /// Access read from what `routes!(…)` produced.
    fn access(route: UtoipaMethodRouter) -> Result<Access, String> {
        Access::try_from(&route.1)
    }

    /// `security(())` gives a public route.
    #[test]
    fn empty_requirement_is_public() {
        assert_eq!(access(routes!(public)), Ok(Access::Public));
    }

    /// `security(("session" = []))` gives a signed-in route.
    #[test]
    fn session_without_scope_is_signed_in() {
        assert_eq!(access(routes!(signed_in)), Ok(Access::SignedIn));
    }

    /// R109: no `security(...)` is refused, and the error names the route.
    #[test]
    fn missing_security_is_refused_and_names_the_route() {
        let err = access(routes!(missing)).unwrap_err();
        assert!(err.starts_with("GET /missing: no security declared"), "{err}");
    }

    /// R110: "public or signed in" is refused.
    #[test]
    fn mixed_requirements_are_refused() {
        let err = access(routes!(mixed)).unwrap_err();
        assert!(err.contains("GET /mixed"), "{err}");
    }

    /// R110: an unknown scheme is refused.
    #[test]
    fn unknown_scheme_is_refused() {
        let err = access(routes!(unknown)).unwrap_err();
        assert!(err.contains(r#"unknown security scheme "api_key""#), "{err}");
    }

    /// A permission is refused until #23 checks it.
    #[test]
    fn permission_is_refused_before_23() {
        let err = access(routes!(permission)).unwrap_err();
        assert!(err.contains("permissions are not supported yet"), "{err}");
    }

    /// Two handlers mounted together share one middleware, so they must share one access.
    #[test]
    fn handlers_with_different_access_cannot_be_grouped() {
        let err = access(routes!(public, signed_in_post_on_public_url)).unwrap_err();
        assert!(err.contains("must declare the same access"), "{err}");
    }
}
