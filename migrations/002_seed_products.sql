-- Migration: Seed initial products with real 3D asset links
-- Updated to point to local assets which are proxied via /models/ path via Next.js

INSERT INTO products (name, description, category, price, asset_3d_url, asset_thumbnail_url, available_colors)
VALUES
  (
    'Tượng Ganesha Mini',
    'Tượng thần Ganesha in 3D từ resin, cao 15cm. Mang lại bình an và may mắn cho không gian làm việc.',
    'peaceful_corner',
    450000,
    '/models/ganesha_statue.glb',
    '/images/ganesha_thumb.jpg',
    ARRAY['#FF6B35', '#FFFFFF', '#F59E0B']
  ),
  (
    'Móc Khóa JDM Logo',
    'Móc khóa in 3D với logo JDM tùy chỉnh. Phụ kiện không thể thiếu cho tín đồ tốc độ.',
    'speed_passion',
    120000,
    '/models/jdm_keychain.glb',
    '/images/jdm_thumb.jpg',
    ARRAY['#EF4444', '#0F172A', '#3B82F6']
  ),
  (
    'Desk Toy Articulated',
    'Đồ chơi bàn làm việc với khớp xoay linh hoạt. Giúp giải tỏa căng thẳng hiệu quả.',
    'small_joys',
    180000,
    '/models/desk_toy.glb',
    '/images/desk_toy_thumb.jpg',
    ARRAY['#FCD34D', '#10B981', '#EC4899']
  )
ON CONFLICT DO NOTHING;
