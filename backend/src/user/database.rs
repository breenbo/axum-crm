use std::sync::Arc;

use crate::{
    auth::authentication::hash_password,
    database::AppState,
    error::{AppError, AppResult},
    user::models::{NewUser, UpdateMe, User},
};

pub async fn get_user(state: &Arc<AppState>, user_id: i64) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&state.db)
        // await and get the result -> get an option of user
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?
        // transform the option -> result to display error not found
        .ok_or(AppError::NotFound("User".into()))?;

    Ok(user)
}

pub async fn create_user(state: &Arc<AppState>, input: &NewUser) -> AppResult<User> {
    let created = sqlx::query_as::<_, User>(
        "INSERT INTO users (name,email,role,password_hash) VALUES ($1,$2,$3,$4) RETURNING id, name, email, role, created_at",
    )
    .bind(input.name.trim())
    .bind(input.email.trim().to_lowercase())
    .bind(&input.role)
    .bind(hash_password(&input.password)?)
    .fetch_one(&state.db)
    .await?;

    Ok(created)
}

pub async fn get_users(state: &Arc<AppState>) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>("SELECT id, name, email, role, created_at FROM users")
        .fetch_all(&state.db)
        .await?;

    Ok(users)
}

pub async fn delete_user_db(state: &Arc<AppState>, user_id: i64) -> AppResult<()> {
    let res = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(user_id)
        .execute(&state.db)
        .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound("User".into()));
    }

    Ok(())
}

pub async fn update_user_me(
    state: &Arc<AppState>,
    user_id: i64,
    input: &UpdateMe,
) -> AppResult<User> {
    let updated = sqlx::query_as::<_, User>(
        "UPDATE users SET name = $1 FROM users WHERE id = $2 RETURNING id, name, email, role, created_at",
    )
    .bind(&input.name)
    .bind(user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(updated)
}

pub async fn get_hashed_password(state: &Arc<AppState>, user_id: i64) -> AppResult<String> {
    let pass = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_one(&state.db)
        .await?;

    Ok(pass)
}

pub async fn update_password_db(
    state: &Arc<AppState>,
    user_id: i64,
    new_pass: &str,
) -> AppResult<()> {
    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(hash_password(new_pass)?)
        .bind(user_id)
        .execute(&state.db)
        .await?;

    Ok(())
}
