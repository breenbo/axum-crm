use std::sync::Arc;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use super::{
    database::{
        create_user, get_hashed_password, get_user, get_users, update_password_db, update_user_me,
    },
    models::{ChangePasswordInput, NewUser, UpdateMe, User},
};
use crate::{
    auth::{authentication::verify_password, models::AuthUser},
    database::AppState,
    error::{AppError, AppResult, one_of, required},
    user::database::delete_user_db,
};

// GET /users: list all users
pub async fn list(State(state): State<Arc<AppState>>) -> AppResult<Json<Vec<User>>> {
    let users = get_users(&state).await?;

    Ok(Json(users))
}

// POST /users: create a new user - admin only
pub async fn create(
    State(state): State<Arc<AppState>>,
    logged_in: AuthUser,
    Json(input): Json<NewUser>,
) -> AppResult<(StatusCode, Json<User>)> {
    // check if admin first -> forbidden error sent if not admin
    logged_in.require_admin()?; // evaluate with ? to raise an error if needed

    // validate all input fields with the helper
    required(&input.name, "Name")?; // evaluate with ? to raise an error if needed
    required(&input.email, "Email")?;
    // needed with the enum ?
    one_of(input.role.as_str(), &["admin", "member"], "Role")?;

    if input.password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 chars long".to_string(),
        ));
    }

    let created = create_user(&state, &input).await?;

    Ok((StatusCode::OK, Json(created)))
}

// DELETE /users/{uuid}: delete a user - admin only
pub async fn delete_user(
    State(state): State<Arc<AppState>>,
    logged_in: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    // check if admin first -> forbidden error sent if not admin
    logged_in.require_admin()?; // evaluate with ? to raise an error if needed
    //
    if id == logged_in.user_id {
        return Err(AppError::BadRequest(
            "You can't delete yourself".to_string(),
        ));
    }

    delete_user_db(&state, id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// GET /me -> get user data
pub async fn me(State(state): State<Arc<AppState>>, user: AuthUser) -> AppResult<Json<User>> {
    Ok(Json(get_user(&state, user.user_id).await?))
}

// PUT /me -> update user
pub async fn update_me(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(input): Json<UpdateMe>,
) -> AppResult<Json<User>> {
    required(&input.name, "Name")?; // evaluate with ? to raise an error if needed

    let updated = update_user_me(&state, user.user_id, &input).await?;

    Ok(Json(updated))
}

// PUT /auth/password -> update the password
pub async fn update_password(
    State(state): State<Arc<AppState>>,
    user: AuthUser,
    Json(input): Json<ChangePasswordInput>,
) -> AppResult<StatusCode> {
    if input.new_password.len() < 8 {
        return Err(AppError::BadRequest(
            "New password must be at least 8 chars long".to_string(),
        ));
    }

    let current_hash = get_hashed_password(&state, user.user_id).await?;

    if !verify_password(&current_hash, &input.current_password) {
        return Err(AppError::BadRequest(
            "Current password is incorrect".to_string(),
        ));
    }

    update_password_db(&state, user.user_id, &input.new_password).await?;

    // 204: done
    Ok(StatusCode::NO_CONTENT)
}
