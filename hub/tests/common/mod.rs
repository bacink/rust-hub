pub fn test_database_url() -> String {
    std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| {
        "postgres://localhost/hub_test?host=/var/run/postgresql&user=bacink".to_owned()
    })
}

pub fn app() -> laravel::Application {
    hub::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", test_database_url())
        .refresh_database()
        .create()
}
