//! Middleware autentikasi aplikasi pemanggil via Bearer JWT (`typ = "app"`).

use laravel::http::{Middleware, Next, Request, Response, StatusCode};

use crate::actions::applications::{AppAuthError, authenticate_bearer_token};
use crate::http::problem::problem;

#[derive(Debug, Clone, Copy, Default)]
pub struct AuthenticateApplication;

impl Middleware for AuthenticateApplication {
    async fn handle(&self, mut request: Request, next: Next) -> laravel::Result<Response> {
        let correlation_id = request.id().map(str::to_owned);
        let Some(token) = request.bearer_token() else {
            return Ok(problem(
                StatusCode::UNAUTHORIZED,
                "unauthenticated",
                "Unauthorized",
                "Bearer token aplikasi wajib disertakan.",
                correlation_id.as_deref(),
            ));
        };

        match authenticate_bearer_token(token).await {
            Ok(auth) => {
                request.extensions_mut().insert(auth);
                Ok(next.run(request).await)
            }
            Err(AppAuthError::TokenRevoked) => Ok(problem(
                StatusCode::UNAUTHORIZED,
                "token-revoked",
                "Unauthorized",
                "Token autentikasi telah dicabut atau tidak lagi berlaku.",
                correlation_id.as_deref(),
            )),
            Err(AppAuthError::InvalidToken) => Ok(problem(
                StatusCode::UNAUTHORIZED,
                "invalid-token",
                "Unauthorized",
                "Token autentikasi tidak valid atau telah kedaluwarsa.",
                correlation_id.as_deref(),
            )),
            Err(_) => Ok(problem(
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal-error",
                "Internal Server Error",
                "Terjadi kesalahan saat memverifikasi autentikasi aplikasi.",
                correlation_id.as_deref(),
            )),
        }
    }
}
