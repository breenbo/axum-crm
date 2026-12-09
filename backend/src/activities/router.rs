use std::sync::Arc;

use axum::{Router, routing::get};

use super::handlers::{create_activity, get_one_activity, list, remove_activity, update_activity};
use crate::database::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/activities", get(list).post(create_activity))
        .route(
            "/activities/{id}",
            get(get_one_activity)
                .put(update_activity)
                .delete(remove_activity),
        )
}
