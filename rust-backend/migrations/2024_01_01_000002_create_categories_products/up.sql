-- Table des catégories
CREATE TABLE categories (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(100) NOT NULL,
    slug VARCHAR(100) NOT NULL UNIQUE,
    description TEXT,
    image_url VARCHAR(500),
    parent_id UUID REFERENCES categories(id) ON DELETE SET NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    display_order INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index pour la recherche par slug
CREATE INDEX idx_categories_slug ON categories(slug);

-- Trigger pour updated_at
SELECT diesel_manage_updated_at('categories');

-- Table des produits
CREATE TABLE products (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    description TEXT NOT NULL,
    short_description TEXT,
    price NUMERIC(10, 2) NOT NULL,
    compare_at_price NUMERIC(10, 2),
    cost_price NUMERIC(10, 2),
    sku VARCHAR(100) UNIQUE,
    barcode VARCHAR(100),
    quantity INTEGER NOT NULL DEFAULT 0,
    track_quantity BOOLEAN NOT NULL DEFAULT TRUE,
    allow_backorder BOOLEAN NOT NULL DEFAULT FALSE,
    weight_grams INTEGER,
    category_id UUID REFERENCES categories(id) ON DELETE SET NULL,
    image_url VARCHAR(500),
    images JSONB,
    tags JSONB,
    meta_title VARCHAR(255),
    meta_description TEXT,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    is_featured BOOLEAN NOT NULL DEFAULT FALSE,
    rating DOUBLE PRECISION,
    reviews_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index pour la recherche
CREATE INDEX idx_products_slug ON products(slug);
CREATE INDEX idx_products_category_id ON products(category_id);
CREATE INDEX idx_products_is_active ON products(is_active);
CREATE INDEX idx_products_is_featured ON products(is_featured);

-- Trigger pour updated_at
SELECT diesel_manage_updated_at('products');

-- Insérer les catégories par défaut
INSERT INTO categories (name, slug, description, display_order) VALUES
('Détox', 'detox', 'Produits pour purifier et détoxifier l''organisme', 1),
('Beauté', 'beaute', 'Produits pour la beauté de la peau et des cheveux', 2),
('Immunité', 'immunite', 'Produits pour renforcer les défenses naturelles', 3),
('Minceur', 'minceur', 'Produits pour accompagner la perte de poids', 4),
('Bien-être', 'bien-etre', 'Produits pour l''équilibre et la sérénité', 5),
('Soins', 'soins', 'Produits de soins corporels naturels', 6);
