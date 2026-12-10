use std::sync::Arc;

use dotenvy::dotenv;

use crate::{auth::authentication::create_first_admin, config::Config, database::connect_db};

mod activities;
mod auth;
mod config;
mod customers;
mod database;
mod deals;
mod error;
mod health;
mod helpers;
mod leads;
mod login;
mod reports;
mod router;
mod user;

#[tokio::main]
async fn main() {
    // 0. enabling tracing
    tracing_subscriber::fmt().init();

    // 1. read the config
    dotenv().ok();
    let config = Config::new();

    // 2. connect to db
    let state = connect_db(&config).await;

    // 3. run the migrations on the opened dn
    sqlx::migrate!("./migrations")
        .run(&state.db)
        .await
        .expect("unable to run the migrations");

    tracing::info!("db is ready");

    let _ = create_first_admin(&state.db, &config).await;

    // 4. Serve the router
    let address = format!("127.0.0.1:{}", config.port);
    let listener = tokio::net::TcpListener::bind(address)
        .await
        .expect("Unable to listen to localhost");
    tracing::info!("Listener is ready");

    // 5. Launch the router, new pointer to state on every connection -> cheap
    let app = router::create_router(Arc::new(state));
    tracing::info!("Router is ready");

    // 6. Serve the app
    axum::serve(listener, app)
        .await
        .expect("Unable to launch the server");
    tracing::info!("App is ready");
}
