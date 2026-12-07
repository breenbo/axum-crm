use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppResult, required};

#[derive(PartialEq, sqlx::Type, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Source {
    Website,
    Referral,
    Email,
    Other,
    #[serde(rename = "social media")]
    #[sqlx(rename = "social media")]
    SocialMedia,
}

#[derive(PartialEq, sqlx::Type, Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Stage {
    New,
    Contacted,
    Qualified,
    Unqualified,
}

#[derive(PartialEq, sqlx::Type, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Status {
    Active,
    Inactive,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Lead {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub company: String,
    pub phone: String,
    pub source: Source,
    pub stage: Stage,
    pub status: Status,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct LeadInput {
    pub name: String,

    #[serde(default)]
    pub email: String,

    #[serde(default)]
    pub company: String,

    #[serde(default)]
    pub phone: String,

    pub source: Source,
    pub stage: Stage,
    pub status: Status,
}
impl LeadInput {
    pub fn validate(&self) -> AppResult<bool> {
        required(&self.name, "Name")?;
        required(&self.email, "Email")?;

        Ok(true)
    }
}
