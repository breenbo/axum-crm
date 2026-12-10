use std::sync::Arc;

use super::models::Report;
use crate::{
    auth::models::AuthUser,
    database::AppState,
    error::{AppError, AppResult},
    helpers::SearchQuery,
    reports::models::ReportInput,
    user::models::UserRole,
};

pub async fn get_reports(
    state: &Arc<AppState>,
    user: &AuthUser,
    query: SearchQuery,
) -> AppResult<Vec<Report>> {
    let reports = if user.role == UserRole::Admin {
        sqlx::query_as::<_, Report>(
            "
            SELECT r.id, r.title, r.date_from, r.date_to, r.format, r.created_by, r.created_at, u.name AS user_name 
                FROM reports r 
                LEFT JOIN users u ON r.created_by = u.id
                WHERE (r.title ILIKE $1 OR u.name ILIKE $1)
                ORDER BY r.created_by DESC
            ",
        )
        .bind(query.pattern())
        .fetch_all(&state.db)
        .await?
    } else {
        sqlx::query_as::<_, Report>(
            "
            SELECT r.id, r.title, r.date_from, r.date_to, r.format, r.created_by, r.created_at, u.name AS user_name
                FROM reports r 
                LEFT JOIN users u ON r.created_by = u.id
                WHERE (r.title ILIKE $1 OR u.name ILIKE $1) AND r.created_by = $2
                ORDER BY r.created_by DESC
            ",
        )
        .bind(query.pattern())
        .bind(user.user_id)
        .fetch_all(&state.db)
        .await?
    };

    Ok(reports)
}

pub async fn get_report(state: &Arc<AppState>, user: &AuthUser, id: i64) -> AppResult<Report> {
    if user.role == UserRole::Admin {
        sqlx::query_as::<_, Report>(
            "
            SELECT r.id, r.title, r.date_from, r.date_to, r.format, r.created_by, r.created_at, u.name AS user_name 
                FROM reports r 
                LEFT JOIN users u ON r.created_by = u.id
                WHERE r.id = $1
            ",
        )
        .bind(id)
        .fetch_optional(&state.db)
        .await?.ok_or(AppError::NotFound("Report".into()))
    } else {
        sqlx::query_as::<_, Report>(
            "
            SELECT r.id, r.title, r.date_from, r.date_to, r.format, r.created_by, r.created_at, u.name AS user_name
                FROM reports r 
                LEFT JOIN users u ON r.created_by = u.id
                WHERE id = $1 AND r.created_by = $2
            ",
        )
        .bind(id)
        .bind(user.user_id)
        .fetch_optional(&state.db)
        .await?.ok_or(AppError::NotFound("Report".into()))
    }
}

pub async fn create_report(
    state: &Arc<AppState>,
    user: &AuthUser,
    input: &ReportInput,
) -> AppResult<Report> {
    let report_id = sqlx::query_scalar(
        "INSERT INTO reports (title, date_from, date_to, format, created_by) 
            VALUES ($1,$2,$3,$4,$5) 
            RETURNING id",
    )
    .bind(input.title.trim())
    .bind(input.date_from)
    .bind(input.date_to)
    .bind(&input.format)
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;

    let report = get_report(state, user, report_id).await?;

    Ok(report)
}

pub async fn update_report(
    state: &Arc<AppState>,
    user: &AuthUser,
    report_id: i64,
    input: &ReportInput,
) -> AppResult<Report> {
    if user.role == UserRole::Admin {
        sqlx::query(
            "UPDATE reports SET title=$1, date_from=$2, date_to=$3, format=$4
                WHERE id = $5",
        )
        .bind(input.title.trim())
        .bind(input.date_from)
        .bind(input.date_to)
        .bind(&input.format)
        .bind(report_id)
        .execute(&state.db)
        .await?;
    } else {
        sqlx::query(
            "UPDATE reports SET title=$1, date_from=$2, date_to=$3, format=$4
                WHERE id = $5 AND created_by = $6",
        )
        .bind(input.title.trim())
        .bind(input.date_from)
        .bind(input.date_to)
        .bind(&input.format)
        .bind(report_id)
        .bind(user.user_id)
        .execute(&state.db)
        .await?;
    }

    let report = get_report(state, user, report_id).await?;

    Ok(report)
}

pub async fn delete(state: &Arc<AppState>, user: &AuthUser, report_id: i64) -> AppResult<()> {
    if user.role == UserRole::Admin {
        sqlx::query("DELETE FROM reports WHERE id = $1")
            .bind(report_id)
            .execute(&state.db)
            .await?;
    } else {
        sqlx::query("DELETE FROM reports WHERE id = $1 AND created_by = $2")
            .bind(report_id)
            .bind(user.user_id)
            .execute(&state.db)
            .await?;
    }

    Ok(())
}
