//! API konsumen HUB. Prefix `/api` dari framework, diubah menjadi `/api/v1`
//! di `src/lib.rs`; kontrak lengkap ada di `docs/04` Bagian H.

use laravel::http::Json;
use laravel::routing::Router;
use serde_json::{Value, json};

/// `GET /api/v1/health` — liveness/readiness dasar.
///
/// Belum menyentuh database: T01 hanya membuktikan proses hidup dan routing
/// berjalan. Pemeriksaan dependensi ditambahkan bersama T02.
pub async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "bkpsdm-hub",
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

pub fn routes(route: &mut Router) {
    route.get("/health", health);
}
