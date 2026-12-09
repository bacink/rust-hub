//! Handler API aplikasi konsumen (`/api/v1/apps/*`).

use laravel::http::{Json, Request, Response, StatusCode};
use serde::Deserialize;
use serde_json::json;

use crate::actions::applications::{
    AppAuthError, AuthenticatedApplication, exchange_client_credentials,
};
use crate::http::problem::problem;

#[derive(Deserialize)]
struct TokenRequest {
    grant_type: String,
    client_id: String,
    client_secret: String,
    #[serde(default)]
    scope: Option<String>,
}

/// `POST /api/v1/apps/token` — tukar kredensial `client_credentials` menjadi JWT aplikasi.
pub async fn token(request: Request) -> Response {
    let correlation_id = request.id().map(str::to_owned);
    let body = request.content().map_or(&[][..], |bytes| bytes.as_ref());

    let Ok(payload) = serde_json::from_slice::<TokenRequest>(body) else {
        return problem(
            StatusCode::BAD_REQUEST,
            "invalid-request",
            "Bad Request",
            "Payload JSON tidak valid atau field wajib belum lengkap.",
            correlation_id.as_deref(),
        );
    };

    match exchange_client_credentials(
        &payload.grant_type,
        &payload.client_id,
        &payload.client_secret,
        payload.scope.as_deref(),
    )
    .await
    {
        Ok(issued) => Response::new((StatusCode::OK, Json(json!({ "data": issued })))),
        Err(AppAuthError::UnsupportedGrantType) => problem(
            StatusCode::BAD_REQUEST,
            "unsupported-grant-type",
            "Bad Request",
            "grant_type harus bernilai client_credentials.",
            correlation_id.as_deref(),
        ),
        Err(AppAuthError::InvalidClient) => problem(
            StatusCode::UNAUTHORIZED,
            "invalid-client",
            "Unauthorized",
            "Kredensial aplikasi tidak valid atau telah dicabut.",
            correlation_id.as_deref(),
        ),
        Err(AppAuthError::ScopeDenied(scope)) => problem(
            StatusCode::FORBIDDEN,
            "scope-denied",
            "Forbidden",
            format!("Kredensial tidak memiliki scope {scope}."),
            correlation_id.as_deref(),
        ),
        Err(_) => problem(
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal-error",
            "Internal Server Error",
            "Terjadi kesalahan saat menerbitkan token aplikasi.",
            correlation_id.as_deref(),
        ),
    }
}

/// `GET /api/v1/apps/me` — identitas aplikasi dan scope aktif pemegang token.
pub async fn me(request: Request) -> Response {
    let correlation_id = request.id().map(str::to_owned);
    let Some(auth) = request.extension::<AuthenticatedApplication>() else {
        return problem(
            StatusCode::UNAUTHORIZED,
            "unauthenticated",
            "Unauthorized",
            "Identitas aplikasi tidak tersedia.",
            correlation_id.as_deref(),
        );
    };

    Response::new((
        StatusCode::OK,
        Json(json!({
            "data": {
                "application_id": auth.application_id,
                "code": auth.application_code,
                "name": auth.application_name,
                "client_id": auth.client_id,
                "scopes": auth.scopes,
                "token_version": auth.token_version,
            }
        })),
    ))
}
