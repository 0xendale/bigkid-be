use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Status of a custom design job as it progresses through the pipeline.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Pending,
    InReview,
    Quoted,
    InProduction,
    Completed,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Pending => "pending",
            Self::InReview => "in_review",
            Self::Quoted => "quoted",
            Self::InProduction => "in_production",
            Self::Completed => "completed",
        };
        write!(f, "{s}")
    }
}

/// A customer's custom design request stored in the database.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CustomJob {
    pub id: Uuid,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub customer_email: Option<String>,
    pub project_title: Option<String>,
    pub description: String,
    pub category: Option<String>,
    pub reference_images: Option<Vec<String>>,
    pub attachment_urls: Option<Vec<String>>,
    pub estimated_budget: Option<rust_decimal::Decimal>,
    pub desired_deadline: Option<NaiveDate>,
    pub status: Option<String>,
    pub internal_notes: Option<String>,
    pub zalo_conversation_id: Option<String>,
    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

/// Payload accepted by `POST /api/custom/submit`.
#[derive(Debug, Deserialize)]
pub struct CustomJobSubmission {
    pub customer_name: String,
    pub customer_email: Option<String>,
    pub customer_phone: String,
    pub project_title: Option<String>,
    pub description: String,
    pub category: Option<String>,
    pub reference_images: Option<Vec<String>>,
    pub estimated_budget: Option<f64>,
    pub desired_deadline: Option<String>,
}

/// Response returned after a custom job is created.
#[derive(Debug, Serialize)]
pub struct CustomJobResponse {
    pub id: Uuid,
    pub status: String,
    pub message: String,
    pub zalo_redirect_url: Option<String>,
}
