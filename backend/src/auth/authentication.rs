use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use sqlx::{PgPool, query_scalar};

use crate::{
    auth::models::Claims,
    config::Config,
    error::{AppError, AppResult},
};

// ----- PASSWORDS -----
pub fn hash_password(password: &str) -> AppResult<String> {
    Argon2::default()
        .hash_password(password.as_bytes()) // hash the password as bytes because of the fn
        .map(|hash| hash.to_string()) // convert hashed to string to store it
        .map_err(|e| AppError::Internal(e.to_string())) // convert the error to AppError
}

pub fn verify_password(stored_hash: &str, password: &str) -> bool {
    // verfiy that the stored hashed password is a real hash, then verify against the user entry
    match PasswordHash::new(stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

// ----- JWT TOKEN -----
const TOKEN_LIFE_HOUR: i64 = 24;

pub fn create_token(user_id: i64, user_role: &str, secret: &str) -> AppResult<String> {
    let expires = Utc::now() + Duration::hours(TOKEN_LIFE_HOUR);
    let claims = Claims {
        sub: user_id,
        role: user_role.to_string(),
        exp: expires.timestamp() as usize,
    };

    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|e| AppError::Internal(e.to_string()))?;

    encode(&Header::default(), &claims, &key).map_err(|e| AppError::Internal(e.to_string()))
}

// ----- Extractors -----

pub async fn create_first_admin(db: &PgPool, config: &Config) -> AppResult<()> {
    let count: i64 = query_scalar("SELECT COUNT(*) FROM users;")
        .fetch_one(db)
        .await?;

    if count > 0 {
        return Ok(());
    }

    let hash = hash_password(&config.admin_password)?;

    sqlx::query("INSERT INTO users (name, email, password_hash, role) VALUES ($1,$2,$3,'admin');")
        .bind(&config.admin_name)
        .bind(&config.admin_email)
        .bind(&hash)
        .execute(db)
        .await?;

    tracing::info!("Created first admin: {}", &config.admin_email);

    Ok(())
}
