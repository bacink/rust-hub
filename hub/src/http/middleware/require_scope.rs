//! Middleware otorisasi scope token aplikasi.

use laravel::http::{Middleware, Next, Request, Response, StatusCode};

use crate::actions::applications::AuthenticatedApplication;
use crate::http::problem::problem;

#[derive(Debug, Clone)]
pub struct RequireScope {
    scope: String,
}

impl RequireScope {
    #[must_use]
    pub fn new(scope: impl Into<String>) -> Self {
        Self {
            scope: scope.into(),
        }
    }
}

impl Middleware for RequireScope {
    async fn handle(&self, request: Request, next: Next) -> laravel::Result<Response> {
        let correlation_id = request.id().map(str::to_owned);
        let Some(auth) = request.extension::<AuthenticatedApplication>() else {
            return Ok(problem(
                StatusCode::UNAUTHORIZED,
                "unauthenticated",
                "Unauthorized",
                "Identitas aplikasi tidak tersedia.",
                correlation_id.as_deref(),
            ));
        };

        if !auth.has_scope(&self.scope) {
            return Ok(problem(
                StatusCode::FORBIDDEN,
                "scope-denied",
                "Forbidden",
                format!("Token tidak memiliki scope {}.", self.scope),
                correlation_id.as_deref(),
            ));
        }

        Ok(next.run(request).await)
    }
}
