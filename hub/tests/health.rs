mod common;

use laravel::Application;
use laravel::testing::MakesHttpRequests;
use serde_json::json;

#[laravel::test(app = common::app)]
async fn health_endpoint_reports_database_ok(app: Application) {
    app.get("/api/v1/health")
        .await
        .assert_ok()
        .assert_json(json!({
            "status": "ok",
            "service": "bkpsdm-hub",
            "version": env!("CARGO_PKG_VERSION"),
            "checks": {
                "database": "ok",
            },
        }));
}

#[laravel::test(app = common::app)]
async fn framework_up_endpoint_returns_200(app: Application) {
    app.get("/up").await.assert_ok();
}
