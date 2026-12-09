//! Portal web HUB (Inertia). Implementasi layar menyusul di T16/T21 (Bagian K).

use laravel::routing::Router;

async fn index() -> &'static str {
    "BKPSDM HUB — portal belum diaktifkan (T01)"
}

pub fn routes(route: &mut Router) {
    route.get("/", index);
}
