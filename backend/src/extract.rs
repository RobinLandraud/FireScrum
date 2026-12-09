//! Extractors for request inputs: same as axum's, but a rejected input answers with the usual `{ "error": … }`.

use axum::{
    Json,
    extract::{FromRequest, FromRequestParts, Path, Request, rejection::JsonRejection, rejection::PathRejection},
    http::request::Parts,
};

use crate::error::AppError;

/// JSON body of a request. Invalid JSON, a missing field or a wrong `Content-Type` gives axum's status code
/// (400, 422 or 415) with an `ErrorBody`.
pub struct AppJson<T>(pub T);

impl<S, T> FromRequest<S> for AppJson<T>
where
    Json<T>: FromRequest<S, Rejection = JsonRejection>,
    S: Send + Sync,
{
    type Rejection = AppError;

    /// Reads the body with axum's `Json`; its rejection becomes an `AppError` through `From<JsonRejection>`.
    async fn from_request(req: Request, state: &S) -> Result<Self, AppError> {
        let Json(value) = Json::<T>::from_request(req, state).await?;
        Ok(Self(value))
    }
}

/// Parameters of the URL path, e.g. the `{id}` of `/api/tasks/{id}`. A value that does not parse gives a 400
/// with an `ErrorBody`.
pub struct AppPath<T>(pub T);

impl<S, T> FromRequestParts<S> for AppPath<T>
where
    Path<T>: FromRequestParts<S, Rejection = PathRejection>,
    S: Send + Sync,
{
    type Rejection = AppError;

    /// Reads the parameters with axum's `Path`; its rejection becomes an `AppError` through `From<PathRejection>`.
    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, AppError> {
        let Path(value) = Path::<T>::from_request_parts(parts, state).await?;
        Ok(Self(value))
    }
}
