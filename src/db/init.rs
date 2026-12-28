use sqlx::postgres::PgPoolOptions;

pub async fn create_pool() -> Result<sqlx::PgPool, sqlx::Error> {
    let database_url = sienvy::environment::get_db_url().value;

    PgPoolOptions::new()
        .max_connections(super::connection_settings::MAXCONN)
        .connect(&database_url)
        .await
}

pub async fn migrations(pool: &sqlx::PgPool) {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .expect("Failed to run migrations");
}
