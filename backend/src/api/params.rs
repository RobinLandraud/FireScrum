use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

/// Path parameter of the routes that target one item: the `{id}` of the URL, e.g. `IdPath<i64>`.
/// Read by the handler (`AppPath<IdPath<i64>>`) and by the annotation (`params(IdPath<i64>)`).
#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Path)]
pub struct IdPath<T: ToSchema> {
    /// Id of the item named by the URL.
    pub id: T,
}
