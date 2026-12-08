use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use super::{
    database::{
        convert_lead_to_customer, create_lead, delete_lead, get_lead, get_leads, update_lead,
    },
    models::Lead,
};
use crate::{
    auth::models::AuthUser, customers::models::Customer, database::AppState, error::AppResult,
    helpers::SearchQuery, leads::models::LeadInput,
};

// GET /leads?q=
pub async fn list(
    State(state): State<Arc<AppState>>,
    // need to be logged in
    _user: AuthUser,
    // the q?=... search text
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Lead>>> {
    let leads = get_leads(&state, query).await?;

    Ok(Json(leads))
}

// Get /leads/{id}
pub async fn get_one(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Lead>> {
    let lead = get_lead(&state, id).await?;

    Ok(Json(lead))
}

// POST /leads
pub async fn create(
    State(state): State<Arc<AppState>>,
    // need to be logged in
    _user: AuthUser,
    Json(input): Json<LeadInput>,
) -> AppResult<(StatusCode, Json<Lead>)> {
    input.validate()?;

    let created = create_lead(&state, &input).await?;

    Ok((StatusCode::CREATED, Json(created)))
}

// PUT /leads/{id}
pub async fn update(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<LeadInput>,
) -> AppResult<(StatusCode, Json<Lead>)> {
    input.validate()?;

    let updated = update_lead(&state, id, &input).await?;

    Ok((StatusCode::OK, Json(updated)))
}

// DELETE /leads/{id}
pub async fn remove(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    delete_lead(&state, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// POST /leads/{id}/convert: convert lead to customer
pub async fn convert(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    let res = convert_lead_to_customer(&state, id).await?;

    Ok((StatusCode::CREATED, Json(res)))
}
