use std::sync::Arc;

use axum::{
    Router,
    routing::{delete, get, put},
};

use super::handlers::{create, delete_user, list, me, update_me, update_password};
use crate::database::AppState;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/me", get(me).put(update_me))
        .route("/users", get(list).post(create))
        .route("/users/{id}", delete(delete_user))
        .route("/auth/password", put(update_password))
}
