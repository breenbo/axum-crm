use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::config::Config;

const MAX_CONNECTIONS: u32 = 10;

pub struct AppState {
    pub db: PgPool,
    pub jwt_secret: String,
}

// Arc for cheap copy, better than clone
pub async fn connect_db(config: &Config) -> AppState {
    let db = PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect(&config.database_url)
        .await
        .expect("Unable to connect to db");

    AppState {
        db,
        jwt_secret: config.jwt_secret.clone(),
    }
}
