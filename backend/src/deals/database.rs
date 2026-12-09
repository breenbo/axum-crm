use std::sync::Arc;

use super::models::{Deal, DealInput};
use crate::{
    database::AppState,
    error::{AppError, AppResult},
    helpers::SearchQuery,
};

pub async fn get_deals(state: &Arc<AppState>, query: &SearchQuery) -> AppResult<Vec<Deal>> {
    let deals = sqlx::query_as::<_, Deal>(
        "SELECT d.id, d.name, d.amount, d.customer_id, c.name AS customer_name, d.expected_close, d.stage, 
                d.created_at 
            FROM deals d
            LEFT JOIN customers c ON c.id = d.customer_id
            WHERE (d.name ILIKE $1 OR c.name ILIKE $1)
            ORDER BY d.created_at DESC",
    )
    .bind(query.pattern())
    .fetch_all(&state.db)
    .await?;

    Ok(deals)
}

pub async fn get_deal(state: &Arc<AppState>, id: i64) -> AppResult<Deal> {
    let deals = sqlx::query_as::<_, Deal>(
        "SELECT d.id, d.name, d.amount, d.customer_id, c.name AS customer_name, d.expected_close, d.stage, d.created_at 
            FROM deals d
            LEFT JOIN customers c ON c.id = d.customer_id
            WHERE d.id = $1",
    )
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Deal".into()))?;

    Ok(deals)
}

pub async fn create_deal(state: &Arc<AppState>, input: &DealInput) -> AppResult<Deal> {
    let deal_id = sqlx::query_scalar(
        "INSERT INTO deals (name, amount, customer_id, stage, expected_close) 
            VALUES ($1,$2,$3,$4,$5)
            RETURNING id",
    )
    .bind(input.name.trim())
    .bind(input.amount)
    .bind(input.customer_id)
    .bind(&input.stage)
    .bind(input.expected_close)
    .fetch_one(&state.db)
    .await?;

    let deal = get_deal(state, deal_id).await?;

    Ok(deal)
}

pub async fn update_deal(
    state: &Arc<AppState>,
    deal_id: i64,
    input: &DealInput,
) -> AppResult<Deal> {
    sqlx::query(
        "UPDATE deals
            SET name=$1, amount=$2, expected_close=$3, stage=$4, customer_id=$5
            WHERE id=$6",
    )
    .bind(input.name.trim())
    .bind(input.amount)
    .bind(input.expected_close)
    .bind(&input.stage)
    .bind(input.customer_id)
    .bind(deal_id)
    .execute(&state.db)
    .await?;

    let deal = get_deal(state, deal_id).await?;

    Ok(deal)
}

pub async fn remove_deal(state: &Arc<AppState>, deal_id: i64) -> AppResult<()> {
    sqlx::query("DELETE FROM deals WHERE id=$1")
        .bind(deal_id)
        .execute(&state.db)
        .await?;

    Ok(())
}
