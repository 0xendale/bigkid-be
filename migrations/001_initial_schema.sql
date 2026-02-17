-- Big Kid Store — Initial Database Schema
-- Products, Collections, and Custom Jobs tables
-- Run: sqlx migrate run

-- Enable UUID generation
CREATE EXTENSION IF NOT EXISTS "pgcrypto";

-- ============================================================
-- Products table — core catalog with 3D asset references
-- ============================================================
CREATE TABLE products (
    id                  UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name                VARCHAR(255) NOT NULL,
    description         TEXT,
    category            VARCHAR(100),  -- 'small_joys' | 'peaceful_corner' | 'speed_passion'
    price               DECIMAL(10, 2),
    stock_quantity      INTEGER DEFAULT 0,

    -- 3D Asset Management
    asset_3d_url        VARCHAR(500),  -- Path to .glb or Draco-compressed file
    asset_thumbnail_url VARCHAR(500),
    asset_file_size_kb  INTEGER,

    -- Render Configuration (JSONB for flexible camera/lighting/color)
    render_config       JSONB,

    -- Customization Options
    customizable        BOOLEAN DEFAULT FALSE,
    available_colors    TEXT[],        -- e.g. ARRAY['orange','red','blue']

    created_at          TIMESTAMP DEFAULT NOW(),
    updated_at          TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_products_category ON products(category);

-- ============================================================
-- Collections table — curated product groups
-- ============================================================
CREATE TABLE collections (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name            VARCHAR(255) NOT NULL,
    slug            VARCHAR(255) UNIQUE,
    description     TEXT,
    cover_image_url VARCHAR(500),
    display_order   INTEGER DEFAULT 0,
    created_at      TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_collections_slug ON collections(slug);

-- ============================================================
-- Product ↔ Collection many-to-many
-- ============================================================
CREATE TABLE product_collections (
    product_id    UUID REFERENCES products(id) ON DELETE CASCADE,
    collection_id UUID REFERENCES collections(id) ON DELETE CASCADE,
    PRIMARY KEY (product_id, collection_id)
);

-- ============================================================
-- Custom Jobs — customer design requests
-- ============================================================
CREATE TABLE custom_jobs (
    id                    UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    customer_name         VARCHAR(255) NOT NULL,
    customer_email        VARCHAR(255),
    customer_phone        VARCHAR(20),

    -- Design Requirements
    project_title         VARCHAR(255),
    description           TEXT NOT NULL,
    category              VARCHAR(100),
    reference_images      TEXT[],
    attachment_urls       TEXT[],

    -- Budget & Timeline
    estimated_budget      DECIMAL(10, 2),
    desired_deadline      DATE,

    -- Status Tracking
    status                VARCHAR(50) DEFAULT 'pending',
    internal_notes        TEXT,

    -- Integration
    zalo_conversation_id  VARCHAR(255),

    created_at            TIMESTAMP DEFAULT NOW(),
    updated_at            TIMESTAMP DEFAULT NOW()
);

CREATE INDEX idx_custom_jobs_status ON custom_jobs(status);

-- ============================================================
-- Seed: default collections
-- ============================================================
INSERT INTO collections (name, slug, description, display_order) VALUES
    ('Niềm Vui Nhỏ Bé',  'small_joys',      'Keychains, desk toys, and personal accessories',           1),
    ('Góc An Yên',        'peaceful_corner',  'Spiritual decor, meditation objects, and art pieces',      2),
    ('Đam Mê Tốc Độ',    'speed_passion',    'JDM accessories, bike parts, and scale car models',        3);

-- ============================================================
-- Seed: sample products for development
-- ============================================================
INSERT INTO products (name, description, category, price, stock_quantity, asset_3d_url, asset_thumbnail_url, render_config, customizable, available_colors) VALUES
    (
        'Ganesha Desk Statue',
        'Hand-finished 3D printed Ganesha for your peaceful corner. FDM printed with high detail.',
        'peaceful_corner',
        450000,
        15,
        '/assets/3d/ganesha_v2.glb',
        '/assets/thumbnails/ganesha_thumb.jpg',
        '{"default_color": "#FF5733", "rotation": [0, 0, 0], "scale": 1.0, "camera_position": [0, 1.5, 3], "lighting": {"ambient": 0.5, "directional": 0.8}}',
        true,
        ARRAY['orange', 'white', 'gold']
    ),
    (
        'Articulated Dragon Keychain',
        'Flexi-print articulated dragon. Perfect desk companion and keychain.',
        'small_joys',
        120000,
        50,
        '/assets/3d/dragon_keychain.glb',
        '/assets/thumbnails/dragon_thumb.jpg',
        '{"default_color": "#DC2626", "rotation": [0, 0, 0], "scale": 0.8, "camera_position": [0, 1, 4], "lighting": {"ambient": 0.6, "directional": 0.7}}',
        true,
        ARRAY['red', 'blue', 'gold', 'white']
    ),
    (
        'JDM Shift Knob - Liberty Walk',
        'Custom resin-printed shift knob with Liberty Walk logo. Compatible with M10x1.25 thread.',
        'speed_passion',
        350000,
        8,
        '/assets/3d/shift_knob_lw.glb',
        '/assets/thumbnails/shift_knob_thumb.jpg',
        '{"default_color": "#1F2937", "rotation": [0, 0, 0], "scale": 1.2, "camera_position": [0, 1, 3.5], "lighting": {"ambient": 0.4, "directional": 0.9}}',
        true,
        ARRAY['black', 'red', 'carbon']
    );
