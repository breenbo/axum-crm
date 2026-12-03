use sqlx::{PgPool, postgres::PgPoolOptions};

const MAX_CONNECTIONS: u32 = 10;

pub struct AppState {
    pub db: PgPool,
}

pub async fn connect_db(db_url: &str) -> AppState {
    let db = PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect(db_url)
        .await
        .expect("Unable to connect to db");

    AppState { db }
}
