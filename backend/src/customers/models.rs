use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppResult, required};

#[derive(Serialize, sqlx::FromRow)]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub company: String,
    pub phone: String,
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

// serde(default) => field optional
#[derive(Deserialize)]
pub struct CustomerInput {
    pub name: String,
    pub email: String,
    #[serde(default)]
    pub company: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub notes: String,
}
impl CustomerInput {
    pub fn validate(&self) -> AppResult<bool> {
        required(&self.name, "Name")?;
        required(&self.email, "Email")?;

        Ok(true)
    }
}
