//! API konsumen HUB. Prefix `/api` dari framework, diubah menjadi `/api/v1`
//! di `src/lib.rs`; kontrak lengkap ada di `docs/04` Bagian H.

use laravel::http::{Json, StatusCode};
use laravel::routing::Router;
use serde_json::{Value, json};

use crate::http::handlers::api::apps;
use crate::http::middleware::AuthenticateApplication;

/// `GET /api/v1/health` — liveness dan readiness database dasar.
///
/// Tidak membocorkan detail error atau string koneksi ke respons publik.
pub async fn health() -> (StatusCode, Json<Value>) {
    let db_ok = matches!(
        laravel::db::query!("SELECT 1").scalar::<i32>().await,
        Ok(Some(1))
    );

    if db_ok {
        (
            StatusCode::OK,
            Json(json!({
                "status": "ok",
                "service": "bkpsdm-hub",
                "version": env!("CARGO_PKG_VERSION"),
                "checks": {
                    "database": "ok",
                },
            })),
        )
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({
                "status": "degraded",
                "service": "bkpsdm-hub",
                "version": env!("CARGO_PKG_VERSION"),
                "checks": {
                    "database": "error",
                },
            })),
        )
    }
}

pub fn routes(route: &mut Router) {
    route.get("/health", health);
    route.post("/apps/token", apps::token);

    route.middleware(AuthenticateApplication).group(|route| {
        route.get("/apps/me", apps::me);
    });
}
