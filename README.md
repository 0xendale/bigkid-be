# Big Kid Store — Backend API

> High-performance Rust API for [Big Kid Store](../README.md) — a Vietnamese 3D printing studio.  
> **Last Verified:** 2026-02-17

Built with [Axum 0.7](https://github.com/tokio-rs/axum), [SQLx](https://github.com/launchbadge/sqlx), and PostgreSQL 16.

## Features

- **RESTful API** — Strict typing, unified `AppError` enum, JSON error responses
- **3D Asset Streaming** — Serves `.glb` models with Brotli compression, ETag + 304 support
- **Database** — PostgreSQL with compile-time checked queries (SQLx), auto-migrations at startup
- **Custom Jobs** — Multipart file upload with server-side validation
- **Admin Dashboard** — Protected by `x-admin-key` header

## API Endpoints

| Method | Path | Purpose |
|--------|------|---------|
| `GET` | `/api/health` | Health check (status + version) |
| `GET` | `/api/products` | List products (paginated, filterable by category) |
| `GET` | `/api/products/:id` | Single product detail |
| `GET` | `/api/assets/3d/:file` | Stream .glb/.gltf/.hdr with ETag caching |
| `POST` | `/api/custom-jobs` | Submit custom job (multipart) |
| `GET` | `/api/admin/jobs` | List all jobs (admin-key protected) |

## Prerequisites

- **Rust**: Latest stable version ([Install Rust](https://rustup.rs/))
- **Docker**: For running PostgreSQL (optional if you have local Postgres)

## Getting Started

### 1. Environment Setup

Copy the example environment file:

```bash
cd backend
cp .env.example .env
```

Ensure `DATABASE_URL` in `.env` matches your PostgreSQL configuration.

### 2. Database Setup

You can start a PostgreSQL container using the root `docker-compose.yml`:

```bash
# From project root
docker compose up -d
```

Or run migrations manually if you have `sqlx-cli` installed:

```bash
cargo install sqlx-cli
sqlx migrate run
```

### 3. Run the Server

```bash
cargo run
```

The server will start at `http://localhost:3001`.

### 4. API Health Check

```bash
curl http://localhost:3001/api/health
```

## Docker Deployment

Build and run only the backend container:

```bash
docker compose up -d backend
```

## Project Structure

- `src/main.rs`: Entry point and server configuration.
- `src/routes/`: API route handlers (Products, Custom Jobs, Assets).
- `src/models/`: Database structs and type definitions.
- `migrations/`: SQL migration files.
- `assets/3d/`: Directory for storing 3D model files.
