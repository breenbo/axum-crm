use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult, required};

#[derive(PartialEq, sqlx::Type, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "text", rename_all = "lowercase")]
pub enum Stage {
    New,
    Qualified,
    Proposal,
    Negotiation,
    Lost,
    Won,
}

#[derive(sqlx::FromRow, Serialize)]
pub struct Deal {
    pub id: i64,
    pub name: String,
    pub amount: f64,
    pub customer_id: i64,
    pub customer_name: String,
    pub expected_close: Option<NaiveDate>,
    pub stage: Stage,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct DealInput {
    pub name: String,
    pub amount: f64,
    pub customer_id: i64,
    pub expected_close: Option<NaiveDate>,
    pub stage: Stage,
}
impl DealInput {
    pub fn verify(&self) -> AppResult<()> {
        required(&self.name, "Name")?;

        if self.amount < 0.0 || !self.amount.is_finite() {
            return Err(AppError::BadRequest(
                "Amount must be a positive number".into(),
            ));
        }

        Ok(())
    }
}
