//! BKPSDM HUB — central integration platform.
//!
//! Kerangka ini mengikuti `docs/04-spesifikasi-teknis-hub.md` Bagian C.
//! Modul yang belum diisi sengaja kosong: batas modul ditetapkan lebih dulu,
//! implementasi menyusul per task (T01…T22).

pub mod actions;
pub mod crypto;
pub mod integrations;
pub mod jobs;
pub mod models;
pub mod routes;
pub mod security;
pub mod sync;

use std::process::ExitCode;

use laravel::prelude::*;

/// Bangun dan jalankan aplikasi HUB.
pub fn run() -> ExitCode {
    Application::configure()
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .api_prefix("/api/v1")
                .health("/up");
        })
        .run()
}
