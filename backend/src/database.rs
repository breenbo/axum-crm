use std::sync::Arc;

use sqlx::{PgPool, postgres::PgPoolOptions};

const MAX_CONNECTIONS: u32 = 10;

pub struct AppState {
    pub db: PgPool,
    pub jwt_secret: String,
}

// Arc for cheap copy, better than clone
pub async fn connect_db(db_url: &str) -> Arc<AppState> {
    let db = PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .connect(db_url)
        .await
        .expect("Unable to connect to db");

    Arc::new(AppState {
        db,
        jwt_secret: "".to_string(),
    })
}
