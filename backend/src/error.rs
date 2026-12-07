use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

// custom error management
#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound(String),
    Conflict(String),
    Internal(String),
}

// shortcut
pub type AppResult<T> = Result<T, AppError>;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            //400
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            //401
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Please sign in".to_string()),
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                "You are not allowed to do this".to_string(),
            ),
            //404
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, format!("{msg} not found")),
            //409
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            //500
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {msg}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Something went wrong".to_string(),
                )
            }
        };

        (status, Json(json!({"error": message}))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => AppError::NotFound("Record not found".to_string()),
            sqlx::Error::Database(db) => {
                if db.is_unique_violation() {
                    AppError::Conflict("Record already exists".to_string())
                } else if db.is_check_violation() {
                    AppError::BadRequest("Invalid input".to_string())
                } else {
                    AppError::Internal("Error with db".to_string())
                }
            }
            _ => AppError::Internal("Something went wrong".to_string()),
        }
    }
}
// error for extraction json body (missing field, etc.)
impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::BadRequest(rejection.body_text())
    }
}

pub fn one_of(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "{field} must be one of: {}",
            allowed.join(" ")
        )))
    }
}

pub fn required(value: &str, field: &str) -> AppResult<()> {
    if value.trim().is_empty() {
        Err(AppError::BadRequest(format!("{field} is required")))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn blank_test_rejected() {
        assert!(required(" ", "Name").is_err());
        assert!(required("Sarah", "Name").is_ok());
    }

    #[test]
    fn only_listed_values_pass() {
        assert!(one_of("Sarah", &["Sarah", "John"], "Name").is_ok());
        assert!(one_of("Sarah", &["Sam", "John"], "Name").is_err());
    }
}
