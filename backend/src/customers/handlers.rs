use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use super::{
    database::{create_customer, delete_customer, get_customer, get_customers, update_customer},
    models::{Customer, CustomerInput},
};
use crate::{auth::models::AuthUser, database::AppState, error::AppResult, helpers::SearchQuery};

// GET /customers
pub async fn list(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Customer>>> {
    let customers = get_customers(&state, query).await?;

    Ok(Json(customers))
}

// Get /customers/{id}
pub async fn get_one(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Customer>> {
    let customer = get_customer(&state, id).await?;

    Ok(Json(customer))
}

// POST /customers
pub async fn create(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Json(input): Json<CustomerInput>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    input.validate()?;

    let res = create_customer(&state, &input).await?;

    Ok((StatusCode::CREATED, Json(res)))
}

// PUT /customers/{id}
pub async fn update(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<CustomerInput>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    input.validate()?;

    let res = update_customer(&state, id, &input).await?;

    Ok((StatusCode::OK, Json(res)))
}

// DELETE /customers/{id}
pub async fn remove(
    State(state): State<Arc<AppState>>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    delete_customer(&state, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
