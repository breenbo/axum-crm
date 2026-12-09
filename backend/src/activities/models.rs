use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(PartialEq, sqlx::Type, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase", type_name = "text")]
pub enum Type {
    Call,
    Meeting,
    Email,
    Task,
}

#[derive(PartialEq, sqlx::Type, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Status {
    Pending,
    Completed,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Activity {
    pub id: i64,
    pub title: String,
    pub related_to: String,
    pub activity_type: Type,
    pub due_at: Option<DateTime<Utc>>,
    pub status: Status,
    pub notes: String,
    pub created_by: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct ActivityInput {
    pub title: String,
    pub related_to: String,
    pub activity_type: Type,
    pub due_at: Option<DateTime<Utc>>,
    pub status: Status,
    pub notes: String,
}
