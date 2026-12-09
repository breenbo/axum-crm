use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use super::{
    database::{create_deal, get_deal, get_deals, remove_deal, update_deal},
    models::{Deal, DealInput},
};
use crate::{auth::models::AuthUser, database::AppState, error::AppResult, helpers::SearchQuery};

// admin can see all ?
// GET /deals
pub async fn list(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Deal>>> {
    let deals = get_deals(&state, &query).await?;

    Ok(Json(deals))
}

// GET /deals/{id}
pub async fn get_one(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Deal>> {
    let deal = get_deal(&state, id).await?;

    Ok(Json(deal))
}

// POST /deals
pub async fn create(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Json(input): Json<DealInput>,
) -> AppResult<(StatusCode, Json<Deal>)> {
    input.verify()?;

    let deal = create_deal(&state, &input).await?;

    Ok((StatusCode::CREATED, Json(deal)))
}

// PUT /deals/{id}
pub async fn update(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<DealInput>,
) -> AppResult<(StatusCode, Json<Deal>)> {
    input.verify()?;

    let deal = update_deal(&state, id, &input).await?;

    Ok((StatusCode::OK, Json(deal)))
}

// DELETE /deals/{id}
pub async fn remove(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    remove_deal(&state, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
