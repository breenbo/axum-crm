use std::sync::Arc;

use axum::{
    Router,
    routing::{get, post},
};

use super::handlers::{convert, create, get_one, list, remove, update};
use crate::database::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/leads", get(list).post(create))
        .route("/leads/{id}", get(get_one).delete(remove).put(update))
        .route("/leads/{id}/convert", post(convert))
}
