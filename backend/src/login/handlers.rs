use std::sync::Arc;

use axum::{Json, extract::State};

use crate::{
    auth::authentication::{create_token, verify_password},
    database::AppState,
    error::{AppError, AppResult},
    user::{database::get_user, models::UserWithHash},
};

use super::models::{LoginInput, LoginResponse};

// POST /auth/login -> Login
pub async fn login(
    State(state): State<Arc<AppState>>,
    Json(input): Json<LoginInput>,
) -> AppResult<Json<LoginResponse>> {
    let email = input.email.trim().to_lowercase(); // to match the db

    // find the user, if any
    let found = sqlx::query_as::<_, UserWithHash>(
        "SELECT id, role, password_hash FROM users WHERE email = $1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?;

    // return error if user not found and password ok
    let found = match found {
        Some(user) if verify_password(&user.password_hash, &input.password) => user,
        _ => {
            return Err(AppError::BadRequest(
                "Email or password incorrect".to_string(),
            ));
        }
    };

    let token = create_token(found.id, &found.role, &state.jwt_secret)?;
    let user = get_user(&state, found.id).await?;

    Ok(Json(LoginResponse { token, user }))
}
