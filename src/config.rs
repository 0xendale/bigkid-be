use serde::Deserialize;

/// Application configuration loaded from environment variables.
/// No secrets are hardcoded — all values come from `.env` or the OS environment.
#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    /// PostgreSQL connection string
    pub database_url: String,
    /// HTTP server port (default: 3001)
    pub port: u16,
    /// Allowed CORS origin for the frontend (default: http://localhost:3000)
    pub cors_origin: String,
    /// Filesystem path to 3D asset directory (default: ./assets/3d)
    pub assets_path: String,
    /// Filesystem path for customer-uploaded files (default: ./uploads)
    pub uploads_path: String,
    /// Secret key for admin API access (optional, from ADMIN_KEY env var)
    pub admin_key: Option<String>,
}

impl AppConfig {
    /// Load configuration from environment variables.
    /// Returns an error description if any required variable is missing.
    pub fn from_env() -> Result<Self, String> {
        let database_url = std::env::var("DATABASE_URL")
            .map_err(|_| "DATABASE_URL environment variable is required".to_string())?;

        let port = std::env::var("PORT")
            .unwrap_or_else(|_| "3001".to_string())
            .parse::<u16>()
            .map_err(|e| format!("PORT must be a valid u16: {e}"))?;

        let cors_origin = std::env::var("CORS_ORIGIN")
            .unwrap_or_else(|_| "http://localhost:3000".to_string());

        let assets_path = std::env::var("ASSETS_PATH")
            .unwrap_or_else(|_| "./assets/3d".to_string());

        let uploads_path = std::env::var("UPLOADS_PATH")
            .unwrap_or_else(|_| "./uploads".to_string());

        let admin_key = std::env::var("ADMIN_KEY").ok();

        Ok(Self {
            database_url,
            port,
            cors_origin,
            assets_path,
            uploads_path,
            admin_key,
        })
    }
}

