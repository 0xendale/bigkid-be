use axum::{
    extract::{Multipart, State},
    Json,
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::handlers::error::AppError;
use crate::models::custom_job::CustomJobResponse;

/// Shared application state accessible by all route handlers.
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: AppConfig,
}

/// Maximum file size per upload (10 MB).
const MAX_FILE_SIZE: usize = 10 * 1024 * 1024;

/// Maximum number of files per submission.
const MAX_FILE_COUNT: usize = 5;

/// Allowed file extensions for reference images.
const ALLOWED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "pdf"];

/// `POST /api/custom-jobs`
///
/// Accepts a multipart form containing text fields and optional file uploads.
/// Validates all inputs, persists files to the uploads directory, and inserts
/// a new custom job record into the database.
pub async fn submit_custom_job(
    State(state): State<AppState>,
    mut multipart: Multipart,
) -> Result<Json<CustomJobResponse>, AppError> {
    // Collect form fields from multipart stream
    let mut customer_name = String::new();
    let mut customer_phone = String::new();
    let mut customer_email: Option<String> = None;
    let mut project_title: Option<String> = None;
    let mut description = String::new();
    let mut category: Option<String> = None;
    let mut saved_file_paths: Vec<String> = Vec::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::BadRequest(format!("Failed to read multipart field: {e}")))?
    {
        let field_name = field
            .name()
            .unwrap_or("")
            .to_string();

        match field_name.as_str() {
            "customer_name" => {
                customer_name = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Invalid text field: {e}")))?;
            }
            "customer_phone" => {
                customer_phone = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Invalid text field: {e}")))?;
            }
            "customer_email" => {
                let val = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Invalid text field: {e}")))?;
                if !val.is_empty() {
                    customer_email = Some(val);
                }
            }
            "project_title" => {
                let val = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Invalid text field: {e}")))?;
                if !val.is_empty() {
                    project_title = Some(val);
                }
            }
            "description" => {
                description = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Invalid text field: {e}")))?;
            }
            "category" => {
                let val = field
                    .text()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Invalid text field: {e}")))?;
                if !val.is_empty() {
                    category = Some(val);
                }
            }
            // File upload fields
            "files" => {
                if saved_file_paths.len() >= MAX_FILE_COUNT {
                    return Err(AppError::BadRequest(format!(
                        "Maximum {MAX_FILE_COUNT} files allowed"
                    )));
                }

                let original_filename = field
                    .file_name()
                    .unwrap_or("unknown")
                    .to_string();

                // Validate file extension
                let extension = original_filename
                    .rsplit('.')
                    .next()
                    .unwrap_or("")
                    .to_lowercase();

                if !ALLOWED_EXTENSIONS.contains(&extension.as_str()) {
                    return Err(AppError::BadRequest(format!(
                        "File type '.{extension}' is not allowed. Allowed: {}",
                        ALLOWED_EXTENSIONS.join(", ")
                    )));
                }

                // Read file bytes with size check
                let data = field
                    .bytes()
                    .await
                    .map_err(|e| AppError::BadRequest(format!("Failed to read file data: {e}")))?;

                if data.len() > MAX_FILE_SIZE {
                    return Err(AppError::BadRequest(format!(
                        "File '{}' exceeds maximum size of 10MB",
                        original_filename
                    )));
                }

                // Sanitize filename: remove path separators, prepend UUID for uniqueness
                let sanitized_name = original_filename
                    .replace('/', "_")
                    .replace('\\', "_")
                    .replace("..", "_");
                let unique_name = format!("{}_{sanitized_name}", Uuid::new_v4());

                let file_path = std::path::Path::new(&state.config.uploads_path)
                    .join(&unique_name);

                // Persist file to disk
                tokio::fs::write(&file_path, &data)
                    .await
                    .map_err(|e| {
                        tracing::error!("Failed to write uploaded file: {e}");
                        AppError::Internal(format!("Failed to save uploaded file"))
                    })?;

                // Store relative path for DB reference
                saved_file_paths.push(format!("uploads/{unique_name}"));
            }
            // Ignore unknown fields gracefully
            _ => {
                tracing::debug!("Ignoring unknown multipart field: {field_name}");
            }
        }
    }

    // --- Validation ---

    if customer_name.trim().len() < 2 {
        return Err(AppError::BadRequest(
            "Customer name must be at least 2 characters".to_string(),
        ));
    }

    // Vietnamese phone number validation (starts with 0 or +84, followed by 9 digits)
    let phone_digits: String = customer_phone.chars().filter(|c| c.is_ascii_digit()).collect();
    let phone_valid = customer_phone.starts_with("+84") && phone_digits.len() == 11
        || customer_phone.starts_with('0') && phone_digits.len() == 10;
    if !phone_valid {
        return Err(AppError::BadRequest(
            "Phone number must be a valid Vietnamese number (0xx or +84xx)".to_string(),
        ));
    }

    if description.trim().len() < 10 {
        return Err(AppError::BadRequest(
            "Description must be at least 10 characters".to_string(),
        ));
    }

    // --- Database Insert ---

    let job_id = Uuid::new_v4();
    let status = "pending";

    // Store attachment URLs as a PostgreSQL TEXT[] array
    let attachment_urls: Option<Vec<String>> = if saved_file_paths.is_empty() {
        None
    } else {
        Some(saved_file_paths)
    };

    sqlx::query(
        "INSERT INTO custom_jobs \
         (id, customer_name, customer_phone, customer_email, project_title, \
          description, category, attachment_urls, status, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, NOW(), NOW())",
    )
    .bind(job_id)
    .bind(&customer_name)
    .bind(&customer_phone)
    .bind(&customer_email)
    .bind(&project_title)
    .bind(&description)
    .bind(&category)
    .bind(&attachment_urls)
    .bind(status)
    .execute(&state.pool)
    .await
    .map_err(AppError::Database)?;

    tracing::info!(
        job_id = %job_id,
        customer = %customer_name,
        files = attachment_urls.as_ref().map_or(0, |v| v.len()),
        "Custom job submitted successfully"
    );

    Ok(Json(CustomJobResponse {
        id: job_id,
        status: status.to_string(),
        message: format!("Yêu cầu #{job_id} đã được gửi thành công"),
        zalo_redirect_url: Some("https://zalo.me/0349351326".to_string()),
    }))
}
