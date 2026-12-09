//! Handler portal web publik BKPSDM HUB (Inertia + Svelte 5).

use laravel::http::{NoContent, Query, Request, Response, StatusCode};
use laravel::inertia::{self, HttpResponse, Inertia, Page, ValidationErrors, props};
use laravel::routing::Params;
use laravel::time::Dates;
use laravel::validation::Valid;
use serde::Serialize;

use crate::actions::portal_overview::{
    list_public_applications, list_public_integrations, load_overview, load_service_coverage,
    lookup_registry_code,
};
use crate::http::middleware::theme_cookie_header;

#[laravel::query]
#[derive(Debug, Clone, Default)]
pub struct CatalogQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub adapter: Option<String>,
    #[serde(default)]
    pub tab: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CatalogFiltersProp {
    pub q: String,
    pub status: String,
    pub adapter: String,
    pub tab: String,
}

impl CatalogQuery {
    fn to_prop(&self) -> CatalogFiltersProp {
        CatalogFiltersProp {
            q: self.q.as_deref().unwrap_or_default().trim().to_owned(),
            status: self.status.as_deref().unwrap_or_default().trim().to_owned(),
            adapter: self.adapter.as_deref().unwrap_or_default().trim().to_owned(),
            tab: self
                .tab
                .as_deref()
                .map(str::trim)
                .filter(|t| matches!(*t, "integrations" | "applications"))
                .unwrap_or("integrations")
                .to_owned(),
        }
    }
}

#[laravel::input]
#[validate(anyone)]
#[derive(Debug, Clone)]
pub struct StatusCheckInput {
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
}

fn checked_at_label() -> String {
    let now = laravel::now();
    now.format("%Y-%m-%d %H:%M UTC")
}

/// `GET /` — Landing page operasional BKPSDM HUB.
pub async fn index(Query(filters): Query<CatalogQuery>) -> laravel::Result<Page> {
    let filter_prop = filters.to_prop();
    let q = filter_prop.q.clone();
    let status = filter_prop.status.clone();
    let adapter = filter_prop.adapter.clone();

    let q_app = q.clone();
    let status_app = status.clone();

    Ok(inertia::render(
        "Landing",
        props! {
            overview => inertia::lazy(async move || load_overview().await),
            service_matrix => inertia::lazy(async move || load_service_coverage().await),
            integrations => inertia::lazy(async move || {
                list_public_integrations(Some(&q), Some(&status), Some(&adapter)).await
            }),
            applications => inertia::lazy(async move || {
                list_public_applications(Some(&q_app), Some(&status_app)).await
            }),
            filters => filter_prop,
            checked_at => checked_at_label(),
        },
    ))
}

/// `GET /integrasi` — Direktori lengkap integrasi & cakupan adapter HUB.
pub async fn integrations(Query(filters): Query<CatalogQuery>) -> laravel::Result<Page> {
    let filter_prop = filters.to_prop();
    let q = filter_prop.q.clone();
    let status = filter_prop.status.clone();
    let adapter = filter_prop.adapter.clone();

    Ok(inertia::render(
        "Integrations/Index",
        props! {
            overview => inertia::lazy(async move || load_overview().await),
            service_matrix => inertia::lazy(async move || load_service_coverage().await),
            integrations => inertia::lazy(async move || {
                list_public_integrations(Some(&q), Some(&status), Some(&adapter)).await
            }),
            filters => filter_prop,
            checked_at => checked_at_label(),
        },
    ))
}

/// `GET /aplikasi` — Direktori aplikasi konsumen yang terhubung ke HUB.
pub async fn applications(Query(filters): Query<CatalogQuery>) -> laravel::Result<Page> {
    let filter_prop = filters.to_prop();
    let q = filter_prop.q.clone();
    let status = filter_prop.status.clone();

    Ok(inertia::render(
        "Applications/Index",
        props! {
            overview => inertia::lazy(async move || load_overview().await),
            applications => inertia::lazy(async move || {
                list_public_applications(Some(&q), Some(&status)).await
            }),
            filters => filter_prop,
            checked_at => checked_at_label(),
        },
    ))
}

/// `GET /masuk` — Halaman masuk portal admin melalui SSO SIM-ASN (ADR-012).
pub async fn login() -> Page {
    inertia::render(
        "Auth/Login",
        props! {
            sso_provider => "SIM-ASN BKPSDM Kabupaten Karawang",
            sso_flow => "OAuth 2.0 Authorization Code + PKCE (S256)",
            sso_ready => false,
        },
    )
}

/// `POST /cek-status` — Verifikasi status kode aplikasi atau integrasi di registri publik.
pub async fn check_status(
    inertia: Inertia,
    Valid(input): Valid<StatusCheckInput>,
) -> laravel::Result<HttpResponse> {
    let kind = input.kind.as_deref().unwrap_or_default().trim();
    if kind != "application" && kind != "integration" {
        return Ok(inertia.back_with_errors(
            ValidationErrors::new().with("kind", "Pilih jenis entri: Aplikasi atau Integrasi."),
        ));
    }

    let code = input.code.as_deref().unwrap_or_default().trim();
    if code.is_empty() {
        return Ok(inertia.back_with_errors(
            ValidationErrors::new().with("code", "Kode registri wajib diisi."),
        ));
    }

    if code.len() < 2 {
        return Ok(inertia.back_with_errors(
            ValidationErrors::new().with("code", "Kode registri minimal 2 karakter."),
        ));
    }

    if code.len() > 64 {
        return Ok(inertia.back_with_errors(
            ValidationErrors::new().with("code", "Kode registri maksimal 64 karakter."),
        ));
    }

    let valid_chars = code
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !valid_chars {
        return Ok(inertia.back_with_errors(ValidationErrors::new().with(
            "code",
            "Kode hanya boleh berisi huruf, angka, tanda hubung (-), atau garis bawah (_).",
        )));
    }

    let Some(result) = lookup_registry_code(kind, code).await? else {
        let label = if kind == "application" {
            "aplikasi"
        } else {
            "integrasi"
        };
        return Ok(inertia.back_with_errors(ValidationErrors::new().with(
            "code",
            format!("Kode {label} \"{code}\" tidak ditemukan pada registri HUB."),
        )));
    };

    inertia.flash("lookup_result", result);
    Ok(inertia.back())
}

/// `POST /theme/{mode}` — Simpan preferensi tema (`light` / `dark` / `system`) ke cookie.
pub async fn set_theme(Params(mode): Params<String>, request: Request) -> Response {
    let Some(cookie_hdr) = theme_cookie_header(&mode, request.is_secure()) else {
        return Response::new(StatusCode::BAD_REQUEST);
    };

    Response::new(NoContent).with_header("Set-Cookie", cookie_hdr)
}
