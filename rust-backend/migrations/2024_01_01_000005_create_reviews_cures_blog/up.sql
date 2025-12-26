-- Table des avis
CREATE TABLE reviews (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    rating INTEGER NOT NULL CHECK (rating >= 1 AND rating <= 5),
    title VARCHAR(255),
    content TEXT,
    is_verified_purchase BOOLEAN NOT NULL DEFAULT FALSE,
    is_approved BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(user_id, product_id)
);

-- Index pour la recherche
CREATE INDEX idx_reviews_product_id ON reviews(product_id);
CREATE INDEX idx_reviews_user_id ON reviews(user_id);
CREATE INDEX idx_reviews_is_approved ON reviews(is_approved);

-- Trigger pour updated_at
SELECT diesel_manage_updated_at('reviews');

-- Table des cures
CREATE TABLE cures (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    name VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    description TEXT NOT NULL,
    duration_days INTEGER NOT NULL,
    difficulty_level VARCHAR(50) NOT NULL DEFAULT 'easy',
    objectives JSONB NOT NULL,
    benefits JSONB,
    image_url VARCHAR(500),
    price NUMERIC(10, 2) NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT TRUE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index pour la recherche
CREATE INDEX idx_cures_slug ON cures(slug);
CREATE INDEX idx_cures_is_active ON cures(is_active);

-- Trigger pour updated_at
SELECT diesel_manage_updated_at('cures');

-- Table des produits dans les cures
CREATE TABLE cure_products (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    cure_id UUID NOT NULL REFERENCES cures(id) ON DELETE CASCADE,
    product_id UUID NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    day_number INTEGER NOT NULL,
    quantity INTEGER NOT NULL DEFAULT 1,
    instructions TEXT,
    UNIQUE(cure_id, product_id, day_number)
);

-- Index pour la recherche
CREATE INDEX idx_cure_products_cure_id ON cure_products(cure_id);
CREATE INDEX idx_cure_products_product_id ON cure_products(product_id);

-- Table des articles de blog
CREATE TABLE blog_posts (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    title VARCHAR(255) NOT NULL,
    slug VARCHAR(255) NOT NULL UNIQUE,
    content TEXT NOT NULL,
    excerpt TEXT,
    author_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    image_url VARCHAR(500),
    tags JSONB,
    is_published BOOLEAN NOT NULL DEFAULT FALSE,
    published_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index pour la recherche
CREATE INDEX idx_blog_posts_slug ON blog_posts(slug);
CREATE INDEX idx_blog_posts_author_id ON blog_posts(author_id);
CREATE INDEX idx_blog_posts_is_published ON blog_posts(is_published);
CREATE INDEX idx_blog_posts_published_at ON blog_posts(published_at);

-- Trigger pour updated_at
SELECT diesel_manage_updated_at('blog_posts');
