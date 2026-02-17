use axum::{
    extract::{Path, Query, State},
    Json,
};
use uuid::Uuid;

use crate::handlers::error::AppError;
use crate::models::product::{PaginationInfo, Product, ProductListResponse, ProductQueryParams};
use crate::routes::custom_jobs::AppState;

/// Maximum items per page for product listings.
const MAX_PAGE_SIZE: u32 = 50;

/// `GET /api/products`
///
/// Returns a paginated list of products, optionally filtered by category.
pub async fn list_products(
    State(state): State<AppState>,
    Query(params): Query<ProductQueryParams>,
) -> Result<Json<ProductListResponse>, AppError> {
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(20).min(MAX_PAGE_SIZE);
    let offset = (page - 1) * limit;

    // Count total items (with optional category filter)
    let total_items: i64 = match &params.category {
        Some(cat) => {
            sqlx::query_scalar("SELECT COUNT(*) FROM products WHERE category = $1")
                .bind(cat)
                .fetch_one(&state.pool)
                .await
                .map_err(AppError::Database)?
        }
        None => {
            sqlx::query_scalar("SELECT COUNT(*) FROM products")
                .fetch_one(&state.pool)
                .await
                .map_err(AppError::Database)?
        }
    };

    // Fetch products for current page
    let products: Vec<Product> = match &params.category {
        Some(cat) => {
            sqlx::query_as::<_, Product>(
                "SELECT id, name, description, category, price, stock_quantity, \
                 asset_3d_url, asset_thumbnail_url, render_config, customizable, \
                 available_colors, created_at, updated_at \
                 FROM products WHERE category = $1 \
                 ORDER BY created_at DESC \
                 LIMIT $2 OFFSET $3",
            )
            .bind(cat)
            .bind(limit as i64)
            .bind(offset as i64)
            .fetch_all(&state.pool)
            .await
            .map_err(AppError::Database)?
        }
        None => {
            sqlx::query_as::<_, Product>(
                "SELECT id, name, description, category, price, stock_quantity, \
                 asset_3d_url, asset_thumbnail_url, render_config, customizable, \
                 available_colors, created_at, updated_at \
                 FROM products \
                 ORDER BY created_at DESC \
                 LIMIT $1 OFFSET $2",
            )
            .bind(limit as i64)
            .bind(offset as i64)
            .fetch_all(&state.pool)
            .await
            .map_err(AppError::Database)?
        }
    };

    let total_pages = if total_items == 0 {
        1
    } else {
        ((total_items as f64) / (limit as f64)).ceil() as u32
    };

    Ok(Json(ProductListResponse {
        products,
        pagination: PaginationInfo {
            current_page: page,
            total_pages,
            total_items,
        },
    }))
}

/// `GET /api/products/:id`
///
/// Returns a single product by UUID, or 404 if not found.
pub async fn get_product_detail(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Product>, AppError> {
    let product = sqlx::query_as::<_, Product>(
        "SELECT id, name, description, category, price, stock_quantity, \
         asset_3d_url, asset_thumbnail_url, render_config, customizable, \
         available_colors, created_at, updated_at \
         FROM products WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&state.pool)
    .await
    .map_err(AppError::Database)?
    .ok_or_else(|| AppError::NotFound(format!("Product {id} not found")))?;

    Ok(Json(product))
}
