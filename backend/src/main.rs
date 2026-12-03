use dotenvy::dotenv;

use crate::{config::Config, database::connect_db};

mod config;
mod database;
mod error;

#[tokio::main]
async fn main() {
    // 0. enabling tracing
    tracing_subscriber::fmt().init();

    // 1. read the config
    dotenv().ok();
    let config = Config::new();

    // 2. connect to db
    let state = connect_db(&config.database_url).await;

    // 3. run the migrations on the opened dn
    sqlx::migrate!("./migrations")
        .run(&state.db)
        .await
        .expect("unable to run the migrations");

    tracing::info!("db is ready");
}
