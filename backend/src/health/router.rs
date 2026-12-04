use std::sync::Arc;

use axum::{Router, routing::get};

use super::handler::health;
use crate::database::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route("/health", get(health))
}
