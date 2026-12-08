use std::sync::Arc;

use super::models::{Customer, CustomerInput};
use crate::{
    database::AppState,
    error::{AppError, AppResult},
    helpers::SearchQuery,
};

pub async fn get_customers(state: &Arc<AppState>, query: SearchQuery) -> AppResult<Vec<Customer>> {
    let res = sqlx::query_as::<_, Customer>(
        "SELECT * FROM customers
            WHERE name ILIKE $1 OR company ILIKE $1 OR email ILIKE $1
            ORDER BY created_at DESC
        ",
    )
    .bind(query.pattern())
    .fetch_all(&state.db)
    .await?;

    Ok(res)
}

pub async fn get_customer(state: &Arc<AppState>, id: i64) -> AppResult<Customer> {
    sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Customer".into()))
}

pub async fn create_customer(state: &Arc<AppState>, input: &CustomerInput) -> AppResult<Customer> {
    let res = sqlx::query_as::<_, Customer>(
        "INSERT INTO customers (name, email, company, phone, notes) 
            VALUES ($1,$2,$3,$4,$5) 
            RETURNING *",
    )
    .bind(&input.name)
    .bind(&input.email)
    .bind(&input.company)
    .bind(&input.phone)
    .bind(&input.notes)
    .fetch_one(&state.db)
    .await?;

    Ok(res)
}

pub async fn update_customer(
    state: &Arc<AppState>,
    id: i64,
    input: &CustomerInput,
) -> AppResult<Customer> {
    let res = sqlx::query_as::<_, Customer>(
        "UPDATE customers 
            SET name=$1, email=$2, company=$3, phone=$4, notes=$5 
            WHERE id=$6
            RETURNING *",
    )
    .bind(&input.name)
    .bind(&input.email)
    .bind(&input.company)
    .bind(&input.phone)
    .bind(&input.notes)
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Customer".into()))?;

    Ok(res)
}

pub async fn delete_customer(state: &Arc<AppState>, id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM customers WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("Customer".into()));
    }

    Ok(())
}
