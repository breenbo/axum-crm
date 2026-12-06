use std::sync::Arc;

use axum::{Router, routing::post};

use super::handlers::login;
use crate::database::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/login", post(login))
}
