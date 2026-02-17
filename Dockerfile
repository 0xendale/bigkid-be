# ─── Stage 1: Build ──────────────────────────────────────────
FROM rust:1.85-slim AS builder

WORKDIR /app

# Install build dependencies
RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

# Copy manifests first for layer caching
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release && rm -rf src

# Copy real source
COPY src/ src/
COPY migrations/ migrations/

# ─── SQLx Offline Mode ───────────────────────────────────────
# Copy the prepared .sqlx directory to enable offline compilation
COPY .sqlx/ .sqlx/
ENV SQLX_OFFLINE=true

# Build the application
RUN touch src/main.rs && cargo build --release

# ─── Stage 2: Runtime ────────────────────────────────────────
FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y ca-certificates curl && rm -rf /var/lib/apt/lists/*

# Create non-root user
RUN groupadd -r bigkid && useradd -r -g bigkid -d /app bigkid

WORKDIR /app

# Copy compiled binary
COPY --from=builder /app/target/release/big-kid-backend ./big-kid-backend

# Copy migrations for runtime execution
COPY migrations/ migrations/

# Create directories for assets and uploads (owned by non-root user)
RUN mkdir -p assets/3d uploads && chown -R bigkid:bigkid /app

USER bigkid

EXPOSE 3001

HEALTHCHECK --interval=15s --timeout=3s --start-period=10s --retries=3 \
    CMD curl -f http://localhost:3001/api/health || exit 1

CMD ["./big-kid-backend"]
