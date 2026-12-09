use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use super::{
    database::{create, delete, get_act, get_acts, update_act},
    models::Activity,
};
use crate::{
    activities::models::ActivityInput, auth::models::AuthUser, database::AppState,
    error::AppResult, helpers::SearchQuery,
};

pub async fn list(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Activity>>> {
    let acts = get_acts(&state, &user, &query).await?;

    Ok(Json(acts))
}

pub async fn get_one_activity(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Activity>> {
    let act = get_act(&state, &user, id).await?;

    Ok(Json(act))
}

pub async fn create_activity(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(input): Json<ActivityInput>,
) -> AppResult<(StatusCode, Json<Activity>)> {
    let act = create(&state, &user, &input).await?;

    Ok((StatusCode::CREATED, Json(act)))
}

pub async fn update_activity(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(id): Path<i64>,
    Json(input): Json<ActivityInput>,
) -> AppResult<Json<Activity>> {
    let act = update_act(&state, &user, id, &input).await?;

    Ok(Json(act))
}

pub async fn remove_activity(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    delete(&state, &user, id).await?;

    Ok(StatusCode::NO_CONTENT)
}
