//! Helper respons error standar RFC 9457 / Problem Details (Bagian H.4).

use laravel::http::{Json, Response, StatusCode};
use serde_json::json;
use uuid::Uuid;

const ERROR_BASE_URI: &str = "https://hub.bkpsdm.karawangkab.go.id/errors";

/// Bangun respons JSON problem sesuai kontrak `docs/04` Bagian H.4.
pub fn problem(
    status: StatusCode,
    slug: &str,
    title: &str,
    detail: impl Into<String>,
    correlation_id: Option<&str>,
) -> Response {
    let correlation_id = correlation_id
        .map(str::to_owned)
        .unwrap_or_else(|| Uuid::now_v7().to_string());

    Response::new((
        status,
        Json(json!({
            "type": format!("{ERROR_BASE_URI}/{slug}"),
            "title": title,
            "status": status.as_u16(),
            "detail": detail.into(),
            "correlation_id": correlation_id,
        })),
    ))
}
