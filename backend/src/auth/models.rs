use std::sync::Arc;

use axum::{extract::FromRequestParts, http::request::Parts};
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::{Deserialize, Serialize};

use crate::{
    database::AppState,
    error::{AppError, AppResult},
    user::models::UserRole,
};

// ----- AUTH -----
#[derive(Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,     // user id
    pub role: String, // user role
    pub exp: usize,   // expiration time
}

pub struct AuthUser {
    pub user_id: i64,
    pub role: UserRole,
}

impl AuthUser {
    // check if user is admin
    pub fn require_admin(&self) -> AppResult<()> {
        if self.role != UserRole::Admin {
            return Err(AppError::Forbidden);
        }

        Ok(())
    }
}

impl FromRequestParts<Arc<AppState>> for AuthUser {
    type Rejection = AppError;

    // always fired before the handlers -> get the data from the header of the request
    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<AppState>,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get("Authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .ok_or(AppError::Unauthorized)?;

        let key = DecodingKey::from_secret(state.jwt_secret.as_bytes())
            .map_err(|e| AppError::Internal(e.to_string()))?;

        let data = decode::<Claims>(token, &key, &Validation::default())
            .map_err(|_| AppError::Unauthorized)?;

        let role = match data.claims.role.as_str() {
            "admin" => UserRole::Admin,
            _ => UserRole::Member,
        };

        Ok(AuthUser {
            user_id: data.claims.sub,
            role,
        })
    }
}
