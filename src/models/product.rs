use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Represents a product in the Big Kid Store catalog.
/// Each product is associated with a 3D asset (.glb) and optional render configuration.
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    /// One of: 'small_joys', 'peaceful_corner', 'speed_passion'
    pub category: Option<String>,
    pub price: Option<rust_decimal::Decimal>,
    pub stock_quantity: Option<i32>,

    // 3D Asset Management
    /// Relative path or URL to the .glb (or Draco-compressed) model file
    pub asset_3d_url: Option<String>,
    /// Thumbnail image URL for catalog listings
    pub asset_thumbnail_url: Option<String>,
    /// JSONB render configuration (camera, lighting, default color, scale)
    pub render_config: Option<serde_json::Value>,

    // Customization
    pub customizable: Option<bool>,
    /// Available color options for real-time 3D color switching
    pub available_colors: Option<Vec<String>>,

    pub created_at: Option<NaiveDateTime>,
    pub updated_at: Option<NaiveDateTime>,
}

/// Query parameters for the product listing endpoint.
#[derive(Debug, Deserialize)]
pub struct ProductQueryParams {
    pub category: Option<String>,
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

/// Pagination metadata returned alongside product lists.
#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub current_page: u32,
    pub total_pages: u32,
    pub total_items: i64,
}

/// Response body for `GET /api/products`.
#[derive(Debug, Serialize)]
pub struct ProductListResponse {
    pub products: Vec<Product>,
    pub pagination: PaginationInfo,
}
