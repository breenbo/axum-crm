use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

#[derive(PartialEq, sqlx::Type, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
#[sqlx(rename_all = "lowercase", type_name = "text")]
pub enum Format {
    Pdf,
    Csv,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Report {
    pub id: i64,
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
    pub format: Format,
    pub created_by: i64,
    pub created_at: DateTime<Utc>,
}

#[derive(Deserialize)]
pub struct ReportInput {
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
    pub format: Format,
}
