use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::Response,
};
use tokio::fs::File;
use tokio_util::io::ReaderStream;

use crate::handlers::error::AppError;
use crate::routes::custom_jobs::AppState;

/// Allowed 3D and environment asset extensions.
const ALLOWED_EXTENSIONS: &[&str] = &[".glb", ".gltf", ".hdr"];

/// `GET /api/assets/3d/:filename`
///
/// Serves 3D model files (.glb/.gltf) and HDRI environment maps (.hdr)
/// with zero-copy streaming, aggressive caching, and ETag support.
///
/// Returns `304 Not Modified` if the client sends a matching `If-None-Match`
/// header, avoiding unnecessary data transfer for cached assets.
///
/// Security: rejects filenames containing path traversal sequences.
pub async fn serve_3d_asset(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Response, AppError> {
    // Prevent path traversal attacks
    if filename.contains("..") || filename.contains('/') || filename.contains('\\') {
        return Err(AppError::BadRequest(
            "Invalid filename: path traversal is not allowed".to_string(),
        ));
    }

    // Validate file extension against allowlist
    let has_valid_ext = ALLOWED_EXTENSIONS
        .iter()
        .any(|ext| filename.ends_with(ext));

    if !has_valid_ext {
        return Err(AppError::BadRequest(format!(
            "Unsupported file type. Allowed: {}",
            ALLOWED_EXTENSIONS.join(", ")
        )));
    }

    let file_path = std::path::Path::new(&state.config.assets_path).join(&filename);

    let file = File::open(&file_path)
        .await
        .map_err(|_| AppError::NotFound(format!("Asset '{filename}' not found")))?;

    let metadata = file
        .metadata()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read file metadata: {e}")))?;

    let file_size = metadata.len();

    // Generate ETag from filename + file size + modification timestamp
    let modified = metadata
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let etag = format!("\"{filename}-{file_size}-{modified}\"");

    // Check If-None-Match → return 304 if client already has this version
    if let Some(if_none_match) = headers.get(header::IF_NONE_MATCH) {
        if let Ok(client_etag) = if_none_match.to_str() {
            if client_etag == etag {
                return Response::builder()
                    .status(StatusCode::NOT_MODIFIED)
                    .header(header::ETAG, etag)
                    .header(
                        header::CACHE_CONTROL,
                        "public, max-age=31536000, immutable",
                    )
                    .body(axum::body::Body::empty())
                    .map_err(|e| {
                        AppError::Internal(format!("Failed to build 304 response: {e}"))
                    });
            }
        }
    }

    // Determine content type based on extension
    let content_type = if filename.ends_with(".gltf") {
        "model/gltf+json"
    } else if filename.ends_with(".hdr") {
        "application/octet-stream"
    } else {
        "model/gltf-binary"
    };

    // Stream the file using zero-copy ReaderStream
    let stream = ReaderStream::new(file);
    let body = axum::body::Body::from_stream(stream);

    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CONTENT_LENGTH, file_size)
        // Aggressive long-term immutable caching (1 year)
        .header(
            header::CACHE_CONTROL,
            "public, max-age=31536000, immutable",
        )
        .header(header::ETAG, &etag)
        // Allow cross-origin requests for 3D assets
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(body)
        .map_err(|e| AppError::Internal(format!("Failed to build response: {e}")))
}
