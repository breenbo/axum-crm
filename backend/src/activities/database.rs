use std::sync::Arc;

use super::models::{Activity, ActivityInput};
use crate::{
    auth::models::AuthUser,
    database::AppState,
    error::{AppError, AppResult},
    helpers::SearchQuery,
    user::models::UserRole,
};

//admin can access all, other only their activities
pub async fn get_acts(
    state: &Arc<AppState>,
    user: &AuthUser,
    query: &SearchQuery,
) -> AppResult<Vec<Activity>> {
    let acts = if user.role == UserRole::Admin {
        sqlx::query_as::<_, Activity>(
            "SELECT a.id, a.title, a.related_to, a.activity_type, a.due_at, a.status, a.notes, a.created_by, a.created_at, u.name AS user_name
                FROM activities a
                LEFT JOIN users u ON a.created_by = u.id
                WHERE (a.title ILIKE $1 OR u.name ILIKE $1)
                ORDER BY a.created_at DESC",
        )
        .bind(query.pattern())
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, Activity>(
            "SELECT a.id, a.title, a.related_to, a.activity_type, a.due_at, a.status, a.notes, a.created_by, a.created_at, u.name AS user_name
                FROM activities a
                LEFT JOIN users u ON a.created_by = u.id
                WHERE (a.title ILIKE $1 OR u.name ILIKE $1) AND a.created_by = $2
                ORDER BY a.created_at DESC",
        )
        .bind(query.pattern())
        .bind(user.user_id)
        .fetch_all(&state.db)
        .await?
    };

    Ok(acts)
}

pub async fn get_act(state: &Arc<AppState>, user: &AuthUser, id: i64) -> AppResult<Activity> {
    if user.role == UserRole::Admin {
        return sqlx::query_as::<_, Activity>(
        "SELECT a.id, a.title, a.related_to, a.activity_type, a.due_at, a.status, a.notes, a.created_by, a.created_at, u.name AS user_name
            FROM activities a
            LEFT JOIN users u ON a.created_by = u.id
            WHERE a.id = $1",
    )
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Activity".into()));
    } else {
        return sqlx::query_as::<_, Activity>(
        "SELECT a.id, a.title, a.related_to, a.activity_type, a.due_at, a.status, a.notes, a.created_by, a.created_at, u.name AS user_name
            FROM activities a
            LEFT JOIN users u ON a.created_by = u.id
            WHERE a.id = $1 AND a.created_by = $2",
    )
        .bind(id)
        .bind(user.user_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Activity".into()));
    }
}

pub async fn create(
    state: &Arc<AppState>,
    user: &AuthUser,
    input: &ActivityInput,
) -> AppResult<Activity> {
    let act_id = sqlx::query_scalar(
        "INSERT INTO activities (title, related_to, activity_type, due_at, status, notes, created_by) 
            VALUES ($1,$2,$3,$4,$5,$6,$7)
            RETURNING id",
    )
    .bind(input.title.trim())
    .bind(input.related_to.trim())
    .bind(&input.activity_type)
    .bind(input.due_at)
    .bind(&input.status)
    .bind(input.notes.trim())
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;

    let act = get_act(state, user, act_id).await?;

    Ok(act)
}

pub async fn update_act(
    state: &Arc<AppState>,
    user: &AuthUser,
    act_id: i64,
    input: &ActivityInput,
) -> AppResult<Activity> {
    if user.role == UserRole::Admin {
        sqlx::query(
            "UPDATE activities SET title=$1, related_to=$2, activity_type=$3, due_at=$4, status=$5, notes=$6 WHERE id = $7"
        )
            .bind(input.title.trim())
            .bind(input.related_to.trim())
            .bind(&input.activity_type)
            .bind(input.due_at)
            .bind(&input.status)
            .bind(input.notes.trim())
            .bind(act_id)
            .execute(&state.db)
            .await?;
    } else {
        sqlx::query(
            "UPDATE activities SET title=$1, related_to=$2, activity_type=$3, due_at=$4, status=$5, notes=$6 WHERE id = $7 AND created_by = $8"
        )
            .bind(input.title.trim())
            .bind(input.related_to.trim())
            .bind(&input.activity_type)
            .bind(input.due_at)
            .bind(&input.status)
            .bind(input.notes.trim())
            .bind(act_id)
            .bind(user.user_id)
            .execute(&state.db)
            .await?;
    }

    let act = get_act(state, user, act_id).await?;

    Ok(act)
}

pub async fn delete(state: &Arc<AppState>, user: &AuthUser, act_id: i64) -> AppResult<()> {
    if user.role == UserRole::Admin {
        sqlx::query("DELETE FROM activities WHERE id = $1")
            .bind(act_id)
            .execute(&state.db)
            .await?;
    } else {
        sqlx::query("DELETE FROM activities WHERE id = $1 AND created_by = $2")
            .bind(act_id)
            .bind(user.user_id)
            .execute(&state.db)
            .await?;
    }

    Ok(())
}
