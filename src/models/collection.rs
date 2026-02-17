use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Represents a product collection (e.g. "Niềm Vui Nhỏ Bé", "Góc An Yên", "Đam Mê Tốc Độ").
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Collection {
    pub id: Uuid,
    pub name: String,
    pub slug: Option<String>,
    pub description: Option<String>,
    pub cover_image_url: Option<String>,
    pub display_order: Option<i32>,
    pub created_at: Option<NaiveDateTime>,
}

/// Response body for `GET /api/collections`.
#[derive(Debug, Serialize)]
pub struct CollectionListResponse {
    pub collections: Vec<Collection>,
}
