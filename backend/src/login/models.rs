use serde::{Deserialize, Serialize};

use crate::user::models::User;

// ----- LOGIN -----
#[derive(Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
}
