use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use super::{
    database::{create_report, get_report, get_reports, update_report},
    models::{Report, ReportInput},
};
use crate::{
    auth::models::AuthUser, database::AppState, error::AppResult, helpers::SearchQuery,
    reports::database::delete,
};

pub async fn list(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Report>>> {
    let reports = get_reports(&state, &user, query).await?;

    Ok(Json(reports))
}

pub async fn get_one(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Report>> {
    let report = get_report(&state, &user, id).await?;

    Ok(Json(report))
}

pub async fn create(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(input): Json<ReportInput>,
) -> AppResult<(StatusCode, Json<Report>)> {
    let report = create_report(&state, &user, &input).await?;

    Ok((StatusCode::CREATED, Json(report)))
}

pub async fn update(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ReportInput>,
) -> AppResult<Json<Report>> {
    let report = update_report(&state, &user, id, &input).await?;

    Ok(Json(report))
}

pub async fn remove(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    delete(&state, &user, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
