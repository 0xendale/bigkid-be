use sqlx::{postgres::PgPoolOptions, PgPool};
use std::time::Duration;

/// Maximum number of connection attempts before giving up.
const MAX_RETRIES: u32 = 5;

/// Delay between retry attempts, in seconds.
const RETRY_DELAY_SECS: u64 = 3;

/// Creates a PostgreSQL connection pool with retry logic.
///
/// Retries up to `MAX_RETRIES` times with a `RETRY_DELAY_SECS` delay
/// between attempts, allowing the database container time to start.
/// Pool is configured with a maximum of 5 connections and a 10-second
/// acquire timeout.
///
/// # Errors
/// Returns `sqlx::Error` if all retry attempts are exhausted.
pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    let mut last_error: Option<sqlx::Error> = None;

    for attempt in 1..=MAX_RETRIES {
        tracing::info!(
            attempt = attempt,
            max = MAX_RETRIES,
            "Attempting database connection..."
        );

        match PgPoolOptions::new()
            .max_connections(5)
            .acquire_timeout(Duration::from_secs(10))
            .connect(database_url)
            .await
        {
            Ok(pool) => {
                // Verify the connection is actually usable with a simple query
                match sqlx::query("SELECT 1").execute(&pool).await {
                    Ok(_) => {
                        tracing::info!("Database Connected");
                        return Ok(pool);
                    }
                    Err(e) => {
                        tracing::warn!(
                            attempt = attempt,
                            error = %e,
                            "Pool created but health check query failed"
                        );
                        last_error = Some(e);
                    }
                }
            }
            Err(e) => {
                tracing::warn!(
                    attempt = attempt,
                    error = %e,
                    "Database connection failed, retrying in {RETRY_DELAY_SECS}s..."
                );
                last_error = Some(e);
            }
        }

        // Wait before the next retry (skip delay on last attempt)
        if attempt < MAX_RETRIES {
            tokio::time::sleep(Duration::from_secs(RETRY_DELAY_SECS)).await;
        }
    }

    // All attempts exhausted — return the last error with a clear message
    let err = last_error.expect("at least one attempt was made");
    tracing::error!(
        "Failed to connect to database after {MAX_RETRIES} attempts. \
         Verify that PostgreSQL is running and DATABASE_URL is correct: {err}"
    );
    Err(err)
}

/// Runs all pending SQL migrations from the `migrations/` directory.
///
/// Uses sqlx's built-in migration runner which tracks applied migrations
/// in a `_sqlx_migrations` table.
///
/// # Errors
/// Returns `sqlx::migrate::MigrateError` if a migration fails.
pub async fn run_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    tracing::info!("Running database migrations...");
    sqlx::migrate!("./migrations").run(pool).await?;
    tracing::info!("Database migrations completed successfully");
    Ok(())
}
