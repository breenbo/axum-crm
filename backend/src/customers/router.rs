use std::sync::Arc;

use axum::{Router, routing::get};

use super::handlers::{create, get_one, list, remove, update};
use crate::database::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/customers", get(list).post(create))
        .route("/customers/{id}", get(get_one).put(update).delete(remove))
}
