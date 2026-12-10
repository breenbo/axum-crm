use std::sync::Arc;

use axum::{Router, http::StatusCode, response::IntoResponse};
use tower_http::trace::TraceLayer;

use crate::activities::router::router as activities_router;
use crate::customers::router::router as customer_router;
use crate::database::AppState;
use crate::deals::router::router as deals_router;
use crate::health::router::router as health_router;
use crate::leads::router::router as leads_router;
use crate::login::router::router as login_router;
use crate::reports::router::router as reports_router;
use crate::user::router::router as user_router;

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .merge(health_router())
        .merge(login_router())
        .merge(user_router())
        .merge(leads_router())
        .merge(customer_router())
        .merge(deals_router())
        .merge(activities_router())
        .merge(reports_router())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
        .fallback(not_found)
}

async fn not_found() -> impl IntoResponse {
    (StatusCode::NOT_FOUND, "Route not found")
}
