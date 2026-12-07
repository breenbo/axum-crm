use std::sync::Arc;

use super::models::Lead;
use crate::{
    database::AppState,
    error::{AppError, AppResult},
    helpers::SearchQuery,
    leads::models::LeadInput,
};

pub async fn get_leads(state: &Arc<AppState>, query: SearchQuery) -> AppResult<Vec<Lead>> {
    let leads = sqlx::query_as::<_, Lead>(
        "SELECT * FROM leads 
            WHERE name ILIKE $1 OR company ILIKE $1 OR email ILIKE $1
            ORDER BY created_at DESC",
    )
    .bind(query.pattern())
    .fetch_all(&state.db)
    .await?;

    Ok(leads)
}

pub async fn get_lead(state: &Arc<AppState>, id: i64) -> AppResult<Lead> {
    sqlx::query_as::<_, Lead>("SELECT * FROM leads WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Lead".into()))
}

pub async fn create_lead(state: &Arc<AppState>, input: LeadInput) -> AppResult<Lead> {
    let created = sqlx::query_as::<_, Lead>(
        "INSERT INTO leads (name,email,company,phone,source,stage,status) VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING *")
    .bind(input.name.trim())
    .bind(input.email.trim().to_lowercase())
    .bind(input.company.trim())
    .bind(input.phone.trim())
    .bind(input.source)
    .bind(input.stage)
    .bind(input.status)
    .fetch_one(&state.db)
    .await?;

    Ok(created)
}

pub async fn update_lead(state: &Arc<AppState>, id: i64, input: LeadInput) -> AppResult<Lead> {
    let updated = sqlx::query_as::<_, Lead>(
        "UPDATE leads
            SET name = $1, email = $2, company = $3, phone = $4, source = $5, stage = $6, status = $7
            WHERE id = $8
            RETURNING *
        ")
    .bind(input.name.trim())
    .bind(input.email.trim().to_lowercase())
    .bind(input.company.trim())
    .bind(input.phone.trim())
    .bind(input.source)
    .bind(input.stage)
    .bind(input.status)
    .bind(id)
    .fetch_one(&state.db)
    .await?;

    Ok(updated)
}

pub async fn delete_lead(state: &Arc<AppState>, id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM leads WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Lead".into()));
    }

    Ok(())
}
