//! Portal web HUB (Inertia + Svelte 5).

use laravel::routing::Router;

use crate::http::handlers::portal::landing;

pub fn routes(route: &mut Router) {
    route.get("/", landing::index);
    route.post("/cek-status", landing::check_status);
    route.get("/integrasi", landing::integrations);
    route.get("/aplikasi", landing::applications);
    route.get("/masuk", landing::login);
    route.post("/theme/{mode}", landing::set_theme);
    route.fallback(async || laravel::abort(404));
}
