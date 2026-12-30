use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Target {
    pub id: i64,
    pub url: String,
    pub created_at: String,
    pub last_checked_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateTargetRequest {
    pub url: String,
}

#[derive(Debug)]
pub struct ParsedSoftware {
    pub header: String,
    pub soft_name: String,
    pub version: String,
    pub raw_value: String,
}
