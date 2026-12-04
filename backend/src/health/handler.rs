use std::sync::Arc;

use axum::{Json, extract::State};
use serde_json::{Value, json};

use crate::{database::AppState, error::AppResult};

pub async fn health(State(state): State<Arc<AppState>>) -> AppResult<Json<Value>> {
    sqlx::query!("SELECT 1 AS ok").fetch_one(&state.db).await?;

    Ok(Json(json!({ "status": "ok" })))
}
