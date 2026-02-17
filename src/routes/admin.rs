use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Serialize;
use uuid::Uuid;

use crate::handlers::error::AppError;
use crate::routes::custom_jobs::AppState;

/// Response shape for a single custom job in the admin list.
#[derive(Debug, Serialize)]
pub struct AdminJobEntry {
    pub id: Uuid,
    pub customer_name: String,
    pub customer_phone: Option<String>,
    pub customer_email: Option<String>,
    pub project_title: Option<String>,
    pub category: Option<String>,
    pub status: Option<String>,
    pub attachment_urls: Option<Vec<String>>,
    pub created_at: Option<chrono::NaiveDateTime>,
}

/// `GET /api/admin/jobs`
///
/// Returns all custom job submissions, newest first.
/// Protected by `x-admin-key` header matching the `ADMIN_KEY` environment variable.
///
/// Returns 401 if the key is missing or incorrect.
/// Returns 403 if ADMIN_KEY is not configured on the server.
pub async fn list_jobs(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, AppError> {
    // Ensure ADMIN_KEY is configured on the server
    let expected_key = state
        .config
        .admin_key
        .as_deref()
        .ok_or_else(|| AppError::Internal("ADMIN_KEY is not configured".to_string()))?;

    // Validate the client-provided key
    let provided_key = headers
        .get("x-admin-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    if provided_key != expected_key {
        return Err(AppError::Unauthorized(
            "Invalid or missing admin key".to_string(),
        ));
    }

    // Fetch all jobs, newest first
    let jobs = sqlx::query_as!(
        AdminJobEntry,
        r#"
        SELECT
            id, customer_name, customer_phone, customer_email,
            project_title, category, status, attachment_urls,
            created_at
        FROM custom_jobs
        ORDER BY created_at DESC
        "#
    )
    .fetch_all(&state.pool)
    .await
    .map_err(|e| AppError::Internal(format!("Failed to fetch jobs: {e}")))?;

    Ok((StatusCode::OK, Json(jobs)))
}
